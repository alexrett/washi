//! The app's git secrets in the system's store: the GitHub token, access
//! tokens of other servers (one per repository address), and the app's SSH
//! key with its passphrase.

use gpui_kit::*;

use super::host;

/// The GitHub token (user name: the login).
pub const GITHUB: &str = "washi-github";
/// The app's SSH private key, and its passphrase when it has one.
pub const SSH_KEY: &str = "washi-ssh-key";
pub const SSH_PASSPHRASE: &str = "washi-ssh-passphrase";

/// The entry for the access token of the repository at `url`.
pub fn token_entry(url: &str) -> String {
    format!("washi-git:{url}")
}

/// Keeps `token` (with `username`) for the repository at `url`.
pub fn save_token(url: &str, username: &str, token: &str, cx: &mut App) -> Task<anyhow::Result<()>> {
    cx.write_credentials(&token_entry(url), username, token.as_bytes())
}

/// Forgets the token for `url`.
pub fn forget_token(url: &str, cx: &mut App) {
    cx.delete_credentials(&token_entry(url)).detach();
}

/// An entry's user name and secret, when there is one.
pub async fn read(entry: &str, cx: &mut AsyncApp) -> Option<(String, String)> {
    let task = cx.update(|cx| cx.read_credentials(entry));
    let (user, bytes) = task.await.ok()??;
    let secret = String::from_utf8(bytes).ok().filter(|s| !s.is_empty())?;
    Some((user, secret))
}

/// The GitHub token, when signed in.
pub async fn github_token(cx: &mut AsyncApp) -> Option<String> {
    read(GITHUB, cx).await.map(|(_, token)| token)
}

/// How to log in to the repository at `url`: over SSH the app's key; over
/// HTTPS the token kept for it, else (for GitHub) the account's token. On a
/// computer, also what git and ssh are set up with there.
pub async fn credentials(url: &str, cx: &mut AsyncApp) -> gitsync::Credentials {
    let (known_hosts, system) = cx.update(|cx| {
        let host = host(cx);
        (host.known_hosts(), host.system())
    });
    let mut creds = gitsync::Credentials { known_hosts: Some(known_hosts), system, ..Default::default() };
    if gitsync::is_ssh_url(url) {
        if let Some((_, private_key)) = read(SSH_KEY, cx).await {
            let passphrase = read(SSH_PASSPHRASE, cx).await.map(|(_, p)| p).unwrap_or_default();
            creds.ssh = Some(gitsync::SshKey { private_key, public_key: String::new(), passphrase });
        }
        return creds;
    }
    let token = match read(&token_entry(url), cx).await {
        Some(found) => Some(found),
        None if super::is_github(url) => read(GITHUB, cx).await,
        None => None,
    };
    if let Some((username, token)) = token {
        creds.username = username;
        creds.token = token;
    }
    creds
}

/// Whether the app has an SSH key.
pub fn has_ssh_key(cx: &App) -> bool {
    host(cx).ssh_public_key(cx).is_some()
}

/// The app's public SSH key, for adding to the server.
pub fn ssh_public_key(cx: &App) -> Option<String> {
    host(cx).ssh_public_key(cx)
}

/// Makes a new SSH key and keeps it.
pub fn create_ssh_key(cx: &mut App) -> Task<anyhow::Result<()>> {
    let key = gitsync::generate_ssh_key(&host(cx).key_comment());
    store_ssh_key(key, cx)
}

/// Keeps a private key the user pasted; `None` when `private_key` isn't one.
pub fn import_ssh_key(private_key: &str, passphrase: &str, cx: &mut App) -> Option<Task<anyhow::Result<()>>> {
    if !gitsync::looks_like_private_key(private_key) {
        return None;
    }
    let private_key = format!("{}\n", private_key.trim());
    let public_key = gitsync::ssh_public_key(&private_key).unwrap_or_default();
    Some(store_ssh_key(gitsync::SshKey { private_key, public_key, passphrase: passphrase.to_string() }, cx))
}

/// Writes the key, then remembers its public half (only once the store took
/// the private one: Windows refuses large keys).
fn store_ssh_key(key: gitsync::SshKey, cx: &mut App) -> Task<anyhow::Result<()>> {
    let write = cx.write_credentials(SSH_KEY, "washi", key.private_key.as_bytes());
    let passphrase = if key.passphrase.is_empty() {
        cx.delete_credentials(SSH_PASSPHRASE)
    } else {
        cx.write_credentials(SSH_PASSPHRASE, "washi", key.passphrase.as_bytes())
    };
    let public = key.public_key.clone();
    cx.spawn(async move |cx| {
        write.await?;
        let _ = passphrase.await;
        cx.update(|cx| host(cx).set_ssh_public_key(Some(public), cx));
        Ok(())
    })
}

/// Forgets the SSH key.
pub fn delete_ssh_key(cx: &mut App) {
    cx.delete_credentials(SSH_KEY).detach();
    cx.delete_credentials(SSH_PASSPHRASE).detach();
    host(cx).set_ssh_public_key(None, cx);
}
