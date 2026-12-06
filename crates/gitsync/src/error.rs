//! [`Error`]: what went wrong, in classes the app can act on.

use std::fmt;

use git2::{ErrorClass, ErrorCode};

/// Why an operation failed. `Display` gives one short English sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The remote rejected the username and token (HTTP 401/403) or the SSH
    /// key, or it needs credentials and none were given.
    Auth,
    /// The remote repository (or the requested branch's repository) doesn't
    /// exist, or the token can't see it (hosts answer 404 for private repos).
    NotFound,
    /// The remote couldn't be reached: no connection, DNS, TLS, timeout.
    /// Carries libgit2's message.
    Network(String),
    /// The SSH server's key isn't the one expected (the host's published
    /// key, or the one it showed before): maybe someone is in between.
    /// Carries the host name.
    HostKey(String),
    /// The folder isn't the top of a git repository.
    NotARepo,
    /// A merge, rebase or similar, started by another git app, isn't
    /// finished.
    InProgress,
    /// The repository keeps files in Git LFS, which Washi can't read or
    /// write; syncing would break those files.
    Lfs,
    /// Anything else, as a presentable sentence.
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Auth => f.write_str(
                "The remote rejected the credentials. Check the access token and its permissions, or that the SSH key is added to the server.",
            ),
            Error::NotFound => f.write_str(
                "The remote repository wasn't found. Check the URL and that the token can access it.",
            ),
            Error::Network(msg) => write!(f, "Couldn't reach the remote: {msg}."),
            Error::HostKey(host) => write!(f, "The SSH key of {host} isn't the one it had before, so Washi didn't connect."),
            Error::NotARepo => f.write_str("This folder isn't a git repository."),
            Error::InProgress => f.write_str(
                "A merge or rebase is in progress in this folder. Finish or abort it with git first.",
            ),
            Error::Lfs => f.write_str("This repository uses Git LFS, which Washi doesn't support."),
            Error::Other(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    pub(crate) fn other(msg: impl Into<String>) -> Error {
        Error::Other(msg.into())
    }
}

/// Local (non-network) libgit2 failures: everything is [`Error::Other`].
impl From<git2::Error> for Error {
    fn from(e: git2::Error) -> Error {
        Error::Other(sentence(e.message()))
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Other(sentence(&e.to_string()))
    }
}

/// Classifies a failed network call (clone, fetch, push) to `url`. `auth_rejected` is
/// set when our credentials callback gave up (see `net::Auth`).
pub(crate) fn classify(e: &git2::Error, auth_rejected: bool, url: &str) -> Error {
    if auth_rejected || e.code() == ErrorCode::Auth {
        return Error::Auth;
    }
    let msg = e.message().trim().trim_end_matches('.').to_string();
    let lower = msg.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));

    if has(&["401", "403", "authentication", "credentials", "unauthorized", "forbidden"]) {
        return Error::Auth;
    }
    if has(&[
        "404",
        "could not find repository",
        "repository not found",
        "not a git repository",
        "does not appear to be a git repository",
        "failed to resolve path",
    ]) {
        return Error::NotFound;
    }
    // libgit2 only recognizes a local path as such when it exists.
    let local = url.starts_with("file:") || url.starts_with('/') || url.starts_with('.');
    if local && has(&["unsupported url protocol"]) {
        return Error::NotFound;
    }
    if has(&["unsupported url protocol"]) {
        return Error::other("Use the repository's https:// or SSH address.");
    }
    if e.code() == ErrorCode::Certificate || e.code() == ErrorCode::Timeout {
        return Error::Network(msg);
    }
    match e.class() {
        ErrorClass::Net | ErrorClass::Http | ErrorClass::Ssl => Error::Network(msg),
        _ if has(&["timed out", "failed to connect", "failed to resolve address", "connection"]) => {
            Error::Network(msg)
        }
        _ => Error::Other(sentence(&msg)),
    }
}

/// libgit2's lower-case message as a sentence.
fn sentence(msg: &str) -> String {
    let msg = msg.trim().trim_end_matches('.');
    let mut chars = msg.chars();
    match chars.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
        None => "Git failed.".into(),
    }
}
