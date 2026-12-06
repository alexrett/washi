//! Talking to the remote: credentials, fetching one branch, pushing one
//! branch, and the transfer half of a clone.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::Once;

use git2::cert::CertHostkey;
use git2::{
    AutotagOption, BranchType, CertificateCheckStatus, Cred, CredentialType, Direction, ErrorCode, FetchOptions, Oid,
    ProxyOptions, PushOptions, Remote, RemoteCallbacks, Repository,
};

use crate::error::classify;
use crate::system::{self, Known};
use crate::{Credentials, Error, Progress};

/// libgit2-wide settings, applied once per process: give up on servers that
/// don't connect or answer instead of hanging a background thread forever.
pub(crate) fn init() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        // SAFETY: called once, before any other libgit2 use on this path
        // (the options are process-global and not synchronized).
        let _ = git2::opts::set_server_connect_timeout_in_milliseconds(30_000);
        let _ = git2::opts::set_server_timeout_in_milliseconds(120_000);
    });
}

/// The proxy git's config (`http.proxy`) or the environment names.
fn proxy() -> ProxyOptions<'static> {
    let mut proxy = ProxyOptions::new();
    proxy.auto();
    proxy
}

/// One way to log in over SSH.
enum SshLogin {
    /// A key's text (the app's own, or a file of the computer's).
    Key { private_key: String, passphrase: String },
    /// Whatever keys the SSH agent holds.
    Agent,
}

/// Supplies [`Credentials`] to libgit2 and remembers whether they were
/// rejected.
///
/// libgit2 calls the credentials callback again every time the server
/// turns the last answer down, forever if the callback keeps giving the
/// same (wrong) credentials. Each set of callbacks made by
/// [`Auth::callbacks`] goes through its candidates once: the app's own
/// token or key first, then (with [`Credentials::system`]) the computer's:
/// git's credential helpers, the SSH agent and key files. When they run out
/// the operation fails as an authentication failure.
///
/// It also checks SSH servers' host keys (see `ssh::host_key_ok`) and
/// remembers a host whose key didn't match.
pub(crate) struct Auth<'a> {
    creds: &'a Credentials,
    rejected: Cell<bool>,
    wrong_host: RefCell<Option<String>>,
    /// The SSH port connected to (for known_hosts) and the key files
    /// `~/.ssh/config` names for the host.
    ssh_port: Cell<u16>,
    identity_files: RefCell<Vec<PathBuf>>,
    /// What git's credential helpers said, asked once.
    helper: RefCell<Option<Option<(String, String)>>>,
}

impl<'a> Auth<'a> {
    pub(crate) fn new(creds: &'a Credentials) -> Self {
        Auth {
            creds,
            rejected: Cell::new(false),
            wrong_host: RefCell::new(None),
            ssh_port: Cell::new(22),
            identity_files: RefCell::new(Vec::new()),
            helper: RefCell::new(None),
        }
    }

    fn system(&self) -> bool {
        self.creds.system && system::available()
    }

    /// The URL to connect to for `url`: over SSH, `~/.ssh/config` may name
    /// another host, user or port for it.
    fn resolve(&self, url: &str) -> String {
        if !self.system() || !crate::is_ssh_url(url) {
            return url.to_string();
        }
        match system::resolve_ssh_url(url, system::ssh_config) {
            Some(target) => {
                self.ssh_port.set(target.port);
                *self.identity_files.borrow_mut() = target.identity_files;
                target.url
            }
            None => url.to_string(),
        }
    }

    /// The SSH logins to try, in order.
    fn ssh_logins(&self) -> Vec<SshLogin> {
        let mut logins = Vec::new();
        let mut seen = Vec::new();
        if let Some(key) = &self.creds.ssh {
            seen.push(key.private_key.trim().to_string());
            logins.push(SshLogin::Key { private_key: key.private_key.clone(), passphrase: key.passphrase.clone() });
        }
        if !self.system() {
            return logins;
        }
        if system::agent_available() {
            logins.push(SshLogin::Agent);
        }
        let files: Vec<PathBuf> =
            self.identity_files.borrow().iter().cloned().chain(system::default_identities()).collect();
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            // A key with a passphrase can only be used through the agent.
            if !crate::looks_like_private_key(&text) || crate::ssh_key_is_encrypted(&text) {
                continue;
            }
            let trimmed = text.trim().to_string();
            if seen.contains(&trimmed) {
                continue;
            }
            seen.push(trimmed);
            logins.push(SshLogin::Key { private_key: text, passphrase: String::new() });
        }
        logins
    }

    /// The user names and passwords to try over HTTPS, in order.
    fn https_logins(&self, url: &str, from_url: Option<&str>) -> Vec<(String, String)> {
        let mut logins = Vec::new();
        let Credentials { username, token, .. } = self.creds;
        if !token.is_empty() {
            // Hosts ignore the user name for personal access tokens but
            // libgit2 needs one.
            let user = Some(username.as_str()).filter(|u| !u.is_empty()).or(from_url).unwrap_or("git");
            logins.push((user.to_string(), token.clone()));
        }
        if self.system() {
            let helper = self.helper.borrow_mut().get_or_insert_with(|| system::credential_fill(url)).clone();
            if let Some((user, password)) = helper {
                let user = if user.is_empty() { from_url.unwrap_or("git").to_string() } else { user };
                if !logins.iter().any(|(_, p)| *p == password) {
                    logins.push((user, password));
                }
            }
        }
        logins
    }

    /// Callbacks for one connection.
    pub(crate) fn callbacks<'cb>(&'cb self) -> RemoteCallbacks<'cb> {
        let mut cb = RemoteCallbacks::new();
        let ssh: RefCell<Option<std::vec::IntoIter<SshLogin>>> = RefCell::new(None);
        let https: RefCell<Option<std::vec::IntoIter<(String, String)>>> = RefCell::new(None);
        cb.credentials(move |url, user_from_url, allowed| {
            let fail = |msg: &str| {
                self.rejected.set(true);
                Err(git2::Error::from_str(msg))
            };
            let from_url = user_from_url.filter(|u| !u.is_empty());
            // SSH: first the user name when the URL has none, then the key.
            if allowed.contains(CredentialType::USERNAME) {
                return Cred::username(from_url.unwrap_or("git"));
            }
            if allowed.contains(CredentialType::SSH_MEMORY) || allowed.contains(CredentialType::SSH_KEY) {
                let user = from_url.unwrap_or("git");
                let mut logins = ssh.borrow_mut();
                let first = logins.is_none();
                let next = logins.get_or_insert_with(|| self.ssh_logins().into_iter()).next();
                return match next {
                    Some(SshLogin::Key { private_key, passphrase }) => {
                        let passphrase = Some(passphrase.as_str()).filter(|p| !p.is_empty());
                        // libssh2 derives the public key from the private one.
                        Cred::ssh_key_from_memory(user, None, &private_key, passphrase)
                    }
                    Some(SshLogin::Agent) => Cred::ssh_key_from_agent(user),
                    None if first => fail("the remote needs an SSH key"),
                    None => fail("the remote rejected the SSH key"),
                };
            }
            if !allowed.contains(CredentialType::USER_PASS_PLAINTEXT) {
                return Err(git2::Error::from_str(
                    "the remote asks for a kind of authentication other than username and token",
                ));
            }
            let mut logins = https.borrow_mut();
            let first = logins.is_none();
            let next = logins.get_or_insert_with(|| self.https_logins(url, from_url).into_iter()).next();
            match next {
                Some((user, password)) => Cred::userpass_plaintext(&user, &password),
                None if first => fail("the remote needs a username and access token"),
                None => fail("the remote rejected the credentials"),
            }
        });
        cb.certificate_check(move |cert, host| {
            let Some(hostkey) = cert.as_hostkey() else {
                // TLS: libgit2 checks it against the system's trust store.
                return Ok(CertificateCheckStatus::CertificatePassthrough);
            };
            if self.host_ok(hostkey, host) {
                Ok(CertificateCheckStatus::CertificateOk)
            } else {
                *self.wrong_host.borrow_mut() = Some(host.to_string());
                Err(git2::Error::from_str("the server's SSH key isn't the one expected"))
            }
        });
        cb
    }

    fn host_ok(&self, hostkey: &CertHostkey<'_>, host: &str) -> bool {
        // The computer's known_hosts first: what ssh itself would accept.
        if self.system()
            && !crate::ssh::is_pinned(host)
            && let Some(key) = hostkey.hostkey()
        {
            match system::known_host(host, self.ssh_port.get(), key) {
                Known::Match => return true,
                Known::Mismatch => return false,
                Known::Unknown => {}
            }
        }
        match hostkey.hash_sha256() {
            Some(sha256) => crate::ssh::host_key_ok(host, sha256, self.creds.known_hosts.as_deref().map(Path::new)),
            // libssh2 always offers SHA-256; without it there's nothing to check.
            None => false,
        }
    }

    pub(crate) fn error(&self, e: &git2::Error, url: &str) -> Error {
        if let Some(host) = self.wrong_host.borrow().clone() {
            return Error::HostKey(host);
        }
        classify(e, self.rejected.get(), url)
    }
}

/// A remote to talk to: the named one, or (when `~/.ssh/config` changes
/// where its URL goes) an anonymous one with the resolved URL. Also gives
/// the URL as configured, for error messages.
fn open_remote<'r>(repo: &'r Repository, name: &str, auth: &Auth<'_>) -> Result<(Remote<'r>, String), Error> {
    let remote = repo.find_remote(name)?;
    let url = remote.url().unwrap_or_default().to_string();
    let resolved = auth.resolve(&url);
    if resolved == url {
        Ok((remote, url))
    } else {
        Ok((repo.remote_anonymous(&resolved)?, url))
    }
}

/// The remote to sync with: `origin`, or the only remote there is.
pub(crate) fn default_remote(repo: &Repository) -> Option<String> {
    let names = repo.remotes().ok()?;
    let names: Vec<&str> = names.iter().flatten().flatten().collect();
    if names.contains(&"origin") {
        return Some("origin".into());
    }
    match names.as_slice() {
        [only] => Some(only.to_string()),
        _ => None,
    }
}

/// Where `branch` syncs: the upstream configured for it
/// (`branch.<name>.remote` and `.merge`, as git sets them), else the same
/// name on [`default_remote`]. Gives the remote and the remote's branch.
pub(crate) fn upstream(repo: &Repository, branch: &str) -> Option<(String, String)> {
    if let Ok(config) = repo.config() {
        let remote = config.get_string(&format!("branch.{branch}.remote")).ok();
        let merge = config.get_string(&format!("branch.{branch}.merge")).ok();
        if let (Some(remote), Some(merge)) = (remote, merge)
            && remote != "."
            && repo.find_remote(&remote).is_ok()
            && let Some(name) = merge.strip_prefix("refs/heads/")
        {
            return Some((remote, name.to_string()));
        }
    }
    default_remote(repo).map(|remote| (remote, branch.to_string()))
}

/// Whether `branch` has an upstream configured.
pub(crate) fn has_upstream(repo: &Repository, branch: &str) -> bool {
    repo.find_branch(branch, BranchType::Local).is_ok_and(|b| b.upstream().is_ok())
        || repo.config().is_ok_and(|c| c.get_string(&format!("branch.{branch}.merge")).is_ok())
}

/// Fetches `refs/heads/<branch>` from `remote` into
/// `refs/remotes/<remote>/<branch>` and returns its commit, or `None` (and
/// deletes a stale tracking ref) when the remote has no such branch, e.g.
/// because it is empty.
pub(crate) fn fetch_branch(
    repo: &Repository,
    remote_name: &str,
    branch: &str,
    auth: &Auth<'_>,
) -> Result<Option<Oid>, Error> {
    let (mut remote, url) = open_remote(repo, remote_name, auth)?;
    let net = |e: git2::Error| auth.error(&e, &url);
    let mut conn = remote.connect_auth(Direction::Fetch, Some(auth.callbacks()), Some(proxy())).map_err(net)?;
    let wanted = format!("refs/heads/{branch}");
    let oid = conn.list().map_err(net)?.iter().find(|h| h.name() == wanted).map(|h| h.oid());
    let tracking = format!("refs/remotes/{remote_name}/{branch}");
    let Some(oid) = oid else {
        if let Ok(mut stale) = repo.find_reference(&tracking) {
            stale.delete()?;
        }
        return Ok(None);
    };
    if !repo.odb()?.exists(oid) {
        let mut opts = FetchOptions::new();
        opts.remote_callbacks(auth.callbacks()).download_tags(AutotagOption::None).proxy_options(proxy());
        conn.remote()
            .download(&[format!("+{wanted}:{tracking}")], Some(&mut opts))
            .map_err(net)?;
    }
    drop(conn);
    repo.reference(&tracking, oid, true, "sync: fetch")?;
    Ok(Some(oid))
}

/// How a push ended when it didn't fail outright.
pub(crate) enum Pushed {
    Done,
    /// The remote branch moved since we fetched (non-fast-forward).
    Rejected,
}

/// Pushes `refs/heads/<branch>` to `refs/heads/<remote_branch>` on `remote`.
pub(crate) fn push_branch(
    repo: &Repository,
    remote_name: &str,
    branch: &str,
    remote_branch: &str,
    auth: &Auth<'_>,
) -> Result<Pushed, Error> {
    let (mut remote, url) = open_remote(repo, remote_name, auth)?;
    let refused: RefCell<Option<String>> = RefCell::new(None);
    let mut cb = auth.callbacks();
    cb.push_update_reference(|_name, status| {
        if let Some(status) = status {
            *refused.borrow_mut() = Some(status.to_string());
        }
        Ok(())
    });
    let mut opts = PushOptions::new();
    opts.remote_callbacks(cb).proxy_options(proxy());
    let spec = format!("refs/heads/{branch}:refs/heads/{remote_branch}");
    match push(&mut remote, &spec, &mut opts) {
        Ok(()) => {}
        // libgit2 checks fast-forward itself before sending anything.
        Err(e) if e.code() == ErrorCode::NotFastForward => return Ok(Pushed::Rejected),
        Err(e) => return Err(auth.error(&e, &url)),
    }
    drop(opts);
    match refused.into_inner() {
        None => Ok(Pushed::Done),
        Some(status) => {
            let lower = status.to_lowercase();
            if ["fast-forward", "fast forward", "fetch first", "stale info"].iter().any(|n| lower.contains(n)) {
                Ok(Pushed::Rejected)
            } else {
                Err(Error::other(format!("The remote refused the push: {status}.")))
            }
        }
    }
}

fn push(remote: &mut Remote<'_>, spec: &str, opts: &mut PushOptions<'_>) -> Result<(), git2::Error> {
    #[cfg(test)]
    crate::tests::before_push();
    remote.push(&[spec], Some(opts))
}

/// What the remote has, as found by [`fetch_all`] or [`list_heads`].
pub(crate) struct RemoteHeads {
    /// Branch names and commits.
    pub(crate) branches: Vec<(String, Oid)>,
    /// The branch the remote's HEAD points to, when it says.
    pub(crate) default: Option<String>,
}

impl RemoteHeads {
    /// The branch to work on: the remote's default, else `main` or
    /// `master`, else the first, else `main` (an empty remote).
    pub(crate) fn pick_branch(&self) -> String {
        self.default
            .clone()
            .or_else(|| {
                ["main", "master"]
                    .into_iter()
                    .find(|b| self.branches.iter().any(|(name, _)| name == b))
                    .map(String::from)
            })
            .or_else(|| self.branches.first().map(|(name, _)| name.clone()))
            .unwrap_or_else(|| "main".into())
    }
}

/// The branches `remote` has (`git ls-remote`), without fetching them. Also
/// checks that the remote can be reached and logged in to.
pub(crate) fn list_heads(repo: &Repository, remote_name: &str, auth: &Auth<'_>) -> Result<RemoteHeads, Error> {
    let (mut remote, url) = open_remote(repo, remote_name, auth)?;
    let net = |e: git2::Error| auth.error(&e, &url);
    let conn = remote.connect_auth(Direction::Fetch, Some(auth.callbacks()), Some(proxy())).map_err(net)?;
    heads(&conn, &net)
}

fn heads(
    conn: &git2::RemoteConnection<'_, '_, '_>,
    net: &dyn Fn(git2::Error) -> Error,
) -> Result<RemoteHeads, Error> {
    let branches: Vec<(String, Oid)> = conn
        .list()
        .map_err(net)?
        .iter()
        .filter_map(|h| Some((h.name().strip_prefix("refs/heads/")?.to_string(), h.oid())))
        .collect();
    let default = conn
        .default_branch()
        .ok()
        .and_then(|b| b.as_str().ok().and_then(|s| s.strip_prefix("refs/heads/")).map(String::from));
    Ok(RemoteHeads { branches, default })
}

/// Fetches every branch of `remote` into `refs/remotes/<remote>/*`,
/// reporting transfer progress.
pub(crate) fn fetch_all(
    repo: &Repository,
    remote_name: &str,
    auth: &Auth<'_>,
    progress: &RefCell<&mut dyn FnMut(Progress)>,
) -> Result<RemoteHeads, Error> {
    let (mut remote, url) = open_remote(repo, remote_name, auth)?;
    let net = |e: git2::Error| auth.error(&e, &url);
    let mut conn = remote.connect_auth(Direction::Fetch, Some(auth.callbacks()), Some(proxy())).map_err(net)?;
    let found = heads(&conn, &net)?;
    if !found.branches.is_empty() {
        let mut cb = auth.callbacks();
        cb.transfer_progress(|p| {
            let event = if p.received_objects() < p.total_objects() {
                Progress::Receiving {
                    objects: p.received_objects(),
                    total: p.total_objects(),
                    bytes: p.received_bytes(),
                }
            } else {
                Progress::Resolving { deltas: p.indexed_deltas(), total: p.total_deltas() }
            };
            (progress.borrow_mut())(event);
            true
        });
        let mut opts = FetchOptions::new();
        opts.remote_callbacks(cb).download_tags(AutotagOption::None).proxy_options(proxy());
        let spec = format!("+refs/heads/*:refs/remotes/{remote_name}/*");
        conn.remote().download(&[spec], Some(&mut opts)).map_err(net)?;
    }
    drop(conn);
    for (name, oid) in &found.branches {
        repo.reference(&format!("refs/remotes/{remote_name}/{name}"), *oid, true, "clone")?;
    }
    if let Some(default) = &found.default {
        let _ = repo.reference_symbolic(
            &format!("refs/remotes/{remote_name}/HEAD"),
            &format!("refs/remotes/{remote_name}/{default}"),
            true,
            "clone",
        );
    }
    Ok(found)
}
