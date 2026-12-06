//! Git sync for both apps, on top of `gitsync`: where the app's secrets
//! are kept ([`secrets`]), signing in to GitHub ([`github`]), syncing,
//! cloning and connecting folders with their state ([`Hub`]), and the texts
//! that say how it went ([`error_text`], [`outcome_text`]).
//!
//! Secrets go to the system's store through GPUI: the Keychain on Apple
//! systems, Windows' Credential Manager, the Secret Service on Linux, the
//! Keystore on Android. What else an app keeps (the GitHub account, the
//! public SSH key, the commit author) it keeps itself, behind [`GitHost`].

pub mod github;
mod hub;
pub mod secrets;
mod text;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::*;
use serde::{Deserialize, Serialize};

pub use hub::{Hub, Login, RepoSync, Report, clone, connect, refresh, set_autosync, set_state, sync};
pub use text::{error_text, outcome_text, progress_text};

/// The Washi OAuth app on GitHub (public; the device flow needs no secret).
pub const GITHUB_CLIENT_ID: &str = "Ov23li8tSHOjuR3rM4MO";

/// Who is signed in to GitHub (the token is a secret, see [`secrets`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub login: String,
    pub id: u64,
    /// For commits: the profile name (or the login) and GitHub's private
    /// address.
    pub name: String,
    pub email: String,
}

impl Account {
    pub fn author(&self) -> gitsync::Author {
        gitsync::Author { name: self.name.clone(), email: self.email.clone() }
    }
}

/// Who commits are by, in order of preference.
#[derive(Clone, Debug, Default)]
pub struct Authors {
    /// Chosen for this repository in the app: always used.
    pub chosen: Option<gitsync::Author>,
    /// Used when git isn't set up with a name and address
    /// (`user.name`/`user.email`).
    pub fallback: Option<gitsync::Author>,
}

/// What each app keeps for git sync, and how it works there.
pub trait GitHost: 'static {
    /// The GitHub account signed in to.
    fn account(&self, cx: &App) -> Option<Account>;
    fn set_account(&self, account: Option<Account>, cx: &mut App);
    /// The public half of the app's SSH key, when there is one.
    fn ssh_public_key(&self, cx: &App) -> Option<String>;
    fn set_ssh_public_key(&self, key: Option<String>, cx: &mut App);
    /// The file remembering the SSH host keys of servers seen before.
    fn known_hosts(&self) -> PathBuf;
    /// The comment of SSH keys made here, e.g. "washi@iphone".
    fn key_comment(&self) -> String;
    /// Whether to also use the computer's own git and ssh setup
    /// ([`gitsync::Credentials::system`]).
    fn system(&self) -> bool;
    /// Who commits in the repository at `root` are by.
    fn authors(&self, root: &Path, cx: &App) -> Authors;
}

struct HostGlobal(Rc<dyn GitHost>);

impl Global for HostGlobal {}

/// Sets git sync up; call once at launch.
pub fn init(host: impl GitHost, cx: &mut App) {
    cx.set_global(HostGlobal(Rc::new(host)));
    cx.set_global(Hub::default());
    cx.set_global(github::GitHubState::default());
}

fn host(cx: &App) -> Rc<dyn GitHost> {
    cx.global::<HostGlobal>().0.clone()
}

/// Whether `url` is a GitHub address (HTTPS or SSH).
pub fn is_github(url: &str) -> bool {
    host_of(url).is_some_and(|host| host.eq_ignore_ascii_case("github.com"))
}

/// The server's name in a git URL.
pub fn host_of(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = match url.split_once("://") {
        Some((_, rest)) => rest,
        None if gitsync::is_ssh_url(url) => url.split_once(':')?.0,
        None => return None,
    };
    let authority = rest.split('/').next()?;
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = host.split(':').next()?.trim_matches(['[', ']']);
    (!host.is_empty()).then(|| host.to_string())
}

/// A folder name for a clone of `url`: its last path part.
pub fn folder_for(url: &str) -> String {
    let name = url.trim().trim_end_matches('/').trim_end_matches(".git").rsplit(['/', ':']).next().unwrap_or("notes");
    let name: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':')).collect();
    if name.is_empty() { "notes".into() } else { name }
}

/// A folder in `parent` for a new clone of `url` that isn't taken yet (or
/// is empty): its name, then "name 2" and so on.
pub fn free_folder(parent: &Path, url: &str) -> String {
    let base = folder_for(url);
    (1..)
        .map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") })
        .find(|name| {
            let dir = parent.join(name);
            !dir.exists() || std::fs::read_dir(&dir).map(|mut d| d.next().is_none()).unwrap_or(false)
        })
        .unwrap_or(base)
}

/// `url` as people read it: no `https://` and no `.git`.
pub fn short_url(url: &str) -> String {
    let url = url.trim();
    let url = url.split_once("://").map_or(url, |(_, rest)| rest);
    let url = url.rsplit_once('@').filter(|(user, _)| !user.contains('/')).map_or(url, |(_, rest)| rest);
    url.trim_end_matches('/').trim_end_matches(".git").to_string()
}

#[cfg(test)]
mod tests {
    // Not `super::*`: GPUI's `test` attribute would come along.
    use std::path::PathBuf;

    use super::{folder_for, free_folder, host_of, is_github, short_url};

    #[test]
    fn hosts_and_names() {
        assert_eq!(host_of("https://github.com/me/notes.git").as_deref(), Some("github.com"));
        assert_eq!(host_of("https://me@GitHub.com:443/me/notes").as_deref(), Some("GitHub.com"));
        assert_eq!(host_of("git@github.com:me/notes.git").as_deref(), Some("github.com"));
        assert_eq!(host_of("ssh://git@gitlab.com:2222/me/n.git").as_deref(), Some("gitlab.com"));
        assert_eq!(host_of("/tmp/notes"), None);
        assert!(is_github("git@github.com:me/notes.git"));
        assert!(!is_github("https://gitlab.com/me/notes.git"));
        assert_eq!(folder_for("https://github.com/me/My Notes.git"), "My Notes");
        assert_eq!(folder_for("git@github.com:me/notes"), "notes");
        assert_eq!(folder_for(""), "notes");
        assert_eq!(short_url("https://github.com/me/notes.git"), "github.com/me/notes");
        assert_eq!(short_url("git@github.com:me/notes.git"), "github.com:me/notes");
    }

    #[test]
    fn free_folders_skip_taken_ones() {
        let dir = tempfile_dir();
        assert_eq!(free_folder(&dir, "https://x/notes.git"), "notes");
        std::fs::create_dir(dir.join("notes")).unwrap();
        assert_eq!(free_folder(&dir, "https://x/notes.git"), "notes", "an empty folder will do");
        std::fs::write(dir.join("notes").join("a.md"), "A").unwrap();
        assert_eq!(free_folder(&dir, "https://x/notes.git"), "notes 2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn tempfile_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("washi-shared-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
