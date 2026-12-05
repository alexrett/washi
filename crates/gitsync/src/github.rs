//! GitHub: signing in with the device flow and finding or making the
//! repository to sync with.
//!
//! The device flow suits a phone: the app asks GitHub for a short code
//! ([`start_sign_in`]), the user enters it on github.com/login/device, and
//! the app asks ([`poll_sign_in`]) until GitHub hands out a token. The token
//! then works for the API and as the HTTPS password for git. Every call
//! blocks; run them on a background thread.

use std::time::Duration;

use serde::Deserialize;

/// Why a call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The token is no longer valid (revoked, or the app's access removed).
    Auth,
    /// GitHub couldn't be reached.
    Network(String),
    /// GitHub refused, with its message (e.g. "name already exists on this
    /// account").
    Refused(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Auth => f.write_str("GitHub didn't accept the sign-in. Sign in again."),
            Error::Network(msg) => write!(f, "Couldn't reach GitHub: {msg}."),
            Error::Refused(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for Error {}

/// What the user needs to sign in: enter `user_code` at
/// `verification_uri`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    /// Seconds between polls.
    pub interval: u64,
    /// Seconds the code stays valid.
    pub expires_in: u64,
}

/// Where a sign-in stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignIn {
    /// The user hasn't entered the code yet: ask again after the interval.
    Pending,
    /// Asked too often: ask again after `interval` seconds.
    SlowDown { interval: u64 },
    /// Signed in.
    Token(String),
    /// The user declined.
    Denied,
    /// The code ran out; start over.
    Expired,
}

/// The signed-in account.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct User {
    pub login: String,
    pub id: u64,
    #[serde(default)]
    pub name: Option<String>,
}

impl User {
    /// The name for commits: the profile name, else the login.
    pub fn display_name(&self) -> String {
        self.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| self.login.clone())
    }

    /// GitHub's private commit address for the account, so commits are
    /// linked to it without showing the real address.
    pub fn noreply_email(&self) -> String {
        format!("{}+{}@users.noreply.github.com", self.id, self.login)
    }
}

/// A repository the account can push to.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Repo {
    /// `owner/name`.
    pub full_name: String,
    pub name: String,
    pub private: bool,
    /// The HTTPS address for git.
    pub clone_url: String,
    #[serde(default)]
    pub default_branch: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub permissions: Option<Permissions>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Permissions {
    #[serde(default)]
    pub push: bool,
}

const API: &str = "https://api.github.com";
/// Access to the account's repositories, private ones included: what
/// cloning, pushing and creating a repository need.
const SCOPE: &str = "repo";

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent(concat!("Washi/", env!("CARGO_PKG_VERSION")))
        // Error answers carry GitHub's explanation: read them.
        .http_status_as_error(false)
        .build()
        .into()
}

/// An answer: its status and body.
fn read(result: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<(u16, String), Error> {
    let mut response = result.map_err(|e| Error::Network(e.to_string()))?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().map_err(|e| Error::Network(e.to_string()))?;
    Ok((status, body))
}

/// The message in an API error answer.
fn api_error(status: u16, body: &str) -> Error {
    if status == 401 {
        return Error::Auth;
    }
    #[derive(Deserialize)]
    struct Detail {
        #[serde(default)]
        message: Option<String>,
    }
    #[derive(Deserialize)]
    struct Answer {
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        errors: Vec<Detail>,
    }
    let answer: Option<Answer> = serde_json::from_str(body).ok();
    let detail = answer.as_ref().and_then(|a| a.errors.iter().find_map(|e| e.message.clone()));
    let message = detail.or_else(|| answer.and_then(|a| a.message)).unwrap_or_else(|| format!("GitHub answered {status}"));
    let mut chars = message.chars();
    let message = match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => message,
    };
    Error::Refused(if message.ends_with('.') { message } else { format!("{message}.") })
}

fn parse<T: serde::de::DeserializeOwned>(body: &str) -> Result<T, Error> {
    serde_json::from_str(body).map_err(|e| Error::Refused(format!("Unexpected answer from GitHub ({e}).")))
}

/// Asks GitHub for a code to sign in with. `client_id` is the OAuth app's
/// (with the device flow turned on).
pub fn start_sign_in(client_id: &str) -> Result<DeviceCode, Error> {
    let (status, body) = read(
        agent()
            .post("https://github.com/login/device/code")
            .header("Accept", "application/json")
            .send_form([("client_id", client_id), ("scope", SCOPE)]),
    )?;
    if status != 200 {
        return Err(api_error(status, &body));
    }
    sign_in_error(&body)?;
    parse(&body)
}

/// Asks whether the user has entered the code yet.
pub fn poll_sign_in(client_id: &str, device_code: &str) -> Result<SignIn, Error> {
    let (status, body) = read(
        agent()
            .post("https://github.com/login/oauth/access_token")
            .header("Accept", "application/json")
            .send_form([
                ("client_id", client_id),
                ("device_code", device_code),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ]),
    )?;
    if status != 200 {
        return Err(api_error(status, &body));
    }
    sign_in_answer(&body)
}

#[derive(Deserialize)]
struct TokenAnswer {
    #[serde(default)]
    access_token: Option<String>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    error_description: Option<String>,
    #[serde(default)]
    interval: Option<u64>,
}

/// The sign-in endpoints answer 200 with an `error` field.
fn sign_in_error(body: &str) -> Result<(), Error> {
    let answer: TokenAnswer = parse(body)?;
    match answer.error {
        Some(error) => Err(Error::Refused(answer.error_description.unwrap_or(error))),
        None => Ok(()),
    }
}

fn sign_in_answer(body: &str) -> Result<SignIn, Error> {
    let answer: TokenAnswer = parse(body)?;
    if let Some(token) = answer.access_token.filter(|t| !t.is_empty()) {
        return Ok(SignIn::Token(token));
    }
    match answer.error.as_deref() {
        Some("authorization_pending") => Ok(SignIn::Pending),
        Some("slow_down") => Ok(SignIn::SlowDown { interval: answer.interval.unwrap_or(10) }),
        Some("access_denied") => Ok(SignIn::Denied),
        Some("expired_token") => Ok(SignIn::Expired),
        Some(other) => Err(Error::Refused(answer.error_description.unwrap_or_else(|| other.to_string()))),
        None => Err(Error::Refused("Unexpected answer from GitHub.".into())),
    }
}

fn get(token: &str, path: &str) -> Result<String, Error> {
    let (status, body) = read(
        agent()
            .get(format!("{API}{path}"))
            .header("Accept", "application/vnd.github+json")
            .header("Authorization", format!("Bearer {token}"))
            .header("X-GitHub-Api-Version", "2022-11-28")
            .call(),
    )?;
    if status != 200 {
        return Err(api_error(status, &body));
    }
    Ok(body)
}

/// The account the token belongs to.
pub fn user(token: &str) -> Result<User, Error> {
    parse(&get(token, "/user")?)
}

/// The repositories the account can push to, most recently pushed first
/// (at most 500).
pub fn repos(token: &str) -> Result<Vec<Repo>, Error> {
    let mut all = Vec::new();
    for page in 1..=5 {
        let body = get(
            token,
            &format!("/user/repos?per_page=100&page={page}&sort=pushed&affiliation=owner,collaborator,organization_member"),
        )?;
        let batch: Vec<Repo> = parse(&body)?;
        let done = batch.len() < 100;
        all.extend(batch.into_iter().filter(|r| r.permissions.as_ref().is_none_or(|p| p.push)));
        if done {
            break;
        }
    }
    Ok(all)
}

/// Makes an empty repository on the account (the first sync fills it).
pub fn create_repo(token: &str, name: &str, private: bool) -> Result<Repo, Error> {
    let body = serde_json::json!({
        "name": name.trim(),
        "private": private,
        "description": "Notes from Washi",
        "auto_init": false,
    });
    let (status, body) = read(
        agent()
            .post(format!("{API}/user/repos"))
            .header("Accept", "application/vnd.github+json")
            .header("Authorization", format!("Bearer {token}"))
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("Content-Type", "application/json")
            .send(body.to_string()),
    )?;
    if status != 201 {
        return Err(api_error(status, &body));
    }
    parse(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_answers() {
        assert_eq!(sign_in_answer(r#"{"error":"authorization_pending"}"#).unwrap(), SignIn::Pending);
        assert_eq!(sign_in_answer(r#"{"error":"slow_down","interval":15}"#).unwrap(), SignIn::SlowDown { interval: 15 });
        assert_eq!(sign_in_answer(r#"{"error":"access_denied"}"#).unwrap(), SignIn::Denied);
        assert_eq!(sign_in_answer(r#"{"error":"expired_token"}"#).unwrap(), SignIn::Expired);
        assert_eq!(
            sign_in_answer(r#"{"access_token":"gho_x","token_type":"bearer","scope":"repo"}"#).unwrap(),
            SignIn::Token("gho_x".into())
        );
        assert_eq!(
            sign_in_answer(r#"{"error":"device_flow_disabled","error_description":"Device Flow must be explicitly enabled for this App"}"#),
            Err(Error::Refused("Device Flow must be explicitly enabled for this App".into()))
        );
        assert!(sign_in_error(r#"{"device_code":"d","user_code":"ABCD-1234","verification_uri":"https://github.com/login/device","expires_in":899,"interval":5}"#).is_ok());
    }

    #[test]
    fn api_errors() {
        assert_eq!(api_error(401, r#"{"message":"Bad credentials"}"#), Error::Auth);
        assert_eq!(
            api_error(422, r#"{"message":"Repository creation failed.","errors":[{"resource":"Repository","code":"custom","field":"name","message":"name already exists on this account"}]}"#),
            Error::Refused("Name already exists on this account.".into())
        );
        assert_eq!(api_error(500, "oops"), Error::Refused("GitHub answered 500.".into()));
    }

    #[test]
    fn repos_parse() {
        let body = r#"[{"full_name":"me/notes","name":"notes","private":true,"clone_url":"https://github.com/me/notes.git","default_branch":"main","description":null,"permissions":{"admin":true,"push":true,"pull":true}}]"#;
        let repos: Vec<Repo> = parse(body).unwrap();
        assert_eq!(repos[0].full_name, "me/notes");
        assert!(repos[0].private);
        assert_eq!(repos[0].default_branch.as_deref(), Some("main"));
        let user: User = parse(r#"{"login":"me","id":42,"name":null}"#).unwrap();
        assert_eq!(user.display_name(), "me");
        assert_eq!(user.noreply_email(), "42+me@users.noreply.github.com");
    }
}
