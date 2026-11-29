//! Errors, and turning git's (`LC_ALL=C`) output into one of them.

use std::fmt;
use std::path::PathBuf;

use crate::Operation;

/// Why a git call failed. `Display` gives one short human sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No usable git binary (on macOS: the Command Line Tools aren't installed).
    NotFound,
    /// The operation stopped on conflicts in these files (absolute paths;
    /// may be empty when git reported a conflict without unmerged files).
    /// [`crate::Repo::status`] then usually reports an [`Operation`].
    Conflict { files: Vec<PathBuf> },
    /// A rebase/merge/... is already in progress and has to be continued or
    /// aborted first.
    InProgress(Operation),
    /// The remote refused our credentials, or there are none.
    Auth(String),
    /// The remote couldn't be reached (or didn't answer in time).
    Network(String),
    /// Anything else, with git's own message made presentable.
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFound => f.write_str(
                "Git isn't installed. Install the Xcode Command Line Tools (xcode-select --install).",
            ),
            Error::Conflict { files } => match files.as_slice() {
                [] => f.write_str("There are conflicts to resolve."),
                [one] => write!(f, "Conflict in {}.", file_name(one)),
                many => write!(f, "Conflicts in {} files.", many.len()),
            },
            Error::InProgress(op) => {
                write!(f, "A {op} is in progress. Continue or abort it first.")
            }
            Error::Auth(msg) => write!(f, "Authentication failed: {msg}."),
            Error::Network(msg) => write!(f, "Network error: {msg}."),
            Error::Failed(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for Error {}

fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// What git's output says went wrong; conflict and in-progress need the
/// repository to be completed into an [`Error`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Class {
    Conflict,
    InProgress,
    Error(Error),
}

/// Classifies the text (stdout + stderr) of a failed git call.
pub(crate) fn classify(text: &str) -> Class {
    let lower = text.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));
    let failed = |msg: &str| Class::Error(Error::Failed(msg.to_string()));

    if has(&["applying autostash resulted in conflicts"]) {
        return failed(
            "Your uncommitted changes conflicted with the pulled ones; they were saved in the git stash.",
        );
    }
    if has(&["please tell me who you are", "unable to auto-detect email address"]) {
        return failed(
            "Git doesn't know your name and email yet. Set user.name and user.email in your git config.",
        );
    }
    if has(&[
        "rebase in progress",
        "already a rebase-merge directory",
        "already a rebase-apply directory",
        "you have not concluded your merge",
        "merge_head exists",
        "cherry-pick is already in progress",
        "cherry-pick or revert is already in progress",
    ]) {
        return Class::InProgress;
    }
    if has(&[
        "conflict (",
        "could not apply",
        "resolve all conflicts manually",
        "merge conflict in",
        "needs merge",
        "unmerged files",
        "fix conflicts and then",
        "you need to resolve your current index first",
    ]) {
        return Class::Conflict;
    }

    let auth = |msg: &str| Class::Error(Error::Auth(msg.to_string()));
    if has(&["permission denied (publickey", "no supported authentication methods"]) {
        return auth("the server rejected your SSH key");
    }
    if has(&["host key verification failed"]) {
        return auth("the server's SSH host key isn't trusted yet; connect once from Terminal to accept it");
    }
    if has(&["could not read username", "could not read password", "terminal prompts disabled"]) {
        return auth("no saved credentials for this remote; sign in once from Terminal");
    }
    if has(&[
        "authentication failed",
        "invalid username or password",
        "returned error: 401",
        "returned error: 403",
        "access denied",
    ]) || (lower.contains("remote: permission to") && lower.contains("denied"))
    {
        return auth("the server rejected your credentials");
    }
    if has(&["repository not found"]) {
        return auth("the repository wasn't found, or you don't have access to it");
    }

    if has(&["does not appear to be a git repository"]) {
        return failed("The remote repository doesn't exist or isn't a git repository.");
    }
    let network = |msg: &str| Class::Error(Error::Network(msg.to_string()));
    if has(&["could not resolve host", "nodename nor servname", "name or service not known"]) {
        return network("can't find the server; check your internet connection");
    }
    if has(&[
        "connection refused",
        "connection timed out",
        "operation timed out",
        "network is unreachable",
        "no route to host",
        "failed to connect to",
        "connection reset",
        "connection closed by",
        "early eof",
        "the remote end hung up unexpectedly",
        "unable to access",
        "ssl_",
        "ssl certificate",
        "gnutls",
    ]) {
        return network("can't reach the server");
    }

    if has(&["[rejected]", "non-fast-forward", "fetch first", "failed to push some refs"]) {
        return failed("The remote has changes you don't have yet. Pull first.");
    }
    if has(&["no tracking information", "no upstream branch", "has no upstream"]) {
        return failed("This branch has no upstream branch.");
    }
    if has(&["would be overwritten by"]) {
        return failed("Some local files would be overwritten. Commit or move them first.");
    }
    if has(&["dubious ownership"]) {
        return failed("Git refuses to use this folder because it belongs to another user.");
    }
    if has(&["index.lock"]) {
        return failed(
            "Another git process is using this repository. If none is running, delete .git/index.lock.",
        );
    }
    failed(&generic_message(text))
}

/// The most telling line of git's output: the last `fatal:`/`error:` line,
/// else the last non-hint line.
fn generic_message(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let pick = lines
        .iter()
        .rev()
        .find(|l| l.starts_with("fatal:") || l.starts_with("error:"))
        .or_else(|| lines.iter().rev().find(|l| !l.starts_with("hint:")))
        .copied()
        .unwrap_or("Git failed.");
    let msg = pick
        .trim_start_matches("fatal:")
        .trim_start_matches("error:")
        .trim();
    let mut chars = msg.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_uppercase().chain(chars).collect();
            if !out.ends_with(['.', '!', '?']) {
                out.push('.');
            }
            out
        }
        None => "Git failed.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(text: &str) -> Error {
        match classify(text) {
            Class::Error(e) => e,
            other => panic!("expected an error for {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn classifies_auth() {
        let ssh = "git@github.com: Permission denied (publickey).\r\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.";
        assert!(matches!(err(ssh), Error::Auth(_)));
        let https = "remote: Invalid username or password.\nfatal: Authentication failed for 'https://github.com/a/b.git/'";
        assert!(matches!(err(https), Error::Auth(_)));
        let prompt = "fatal: could not read Username for 'https://github.com': terminal prompts disabled";
        assert!(matches!(err(prompt), Error::Auth(_)));
        assert!(matches!(err("Host key verification failed.\r\nfatal: Could not read from remote repository."), Error::Auth(_)));
        assert!(matches!(err("remote: Permission to a/b.git denied to c.\nfatal: unable to access 'https://github.com/a/b.git/': The requested URL returned error: 403"), Error::Auth(_)));
    }

    #[test]
    fn classifies_network() {
        let ssh = "ssh: Could not resolve hostname github.com: nodename nor servname provided, or not known\r\nfatal: Could not read from remote repository.";
        assert!(matches!(err(ssh), Error::Network(_)));
        let https = "fatal: unable to access 'https://github.com/a/b.git/': Could not resolve host: github.com";
        assert!(matches!(err(https), Error::Network(_)));
        assert!(matches!(err("ssh: connect to host github.com port 22: Operation timed out"), Error::Network(_)));
    }

    #[test]
    fn classifies_conflicts_and_operations() {
        let rebase = "Auto-merging note.md\nCONFLICT (content): Merge conflict in note.md\nerror: could not apply 1a2b3c4... edit\nhint: Resolve all conflicts manually, mark them as resolved with\n";
        assert_eq!(classify(rebase), Class::Conflict);
        assert_eq!(classify("error: Pulling is not possible because you have unmerged files."), Class::Conflict);
        assert_eq!(
            classify("fatal: It seems that there is already a rebase-merge directory, and\nI wonder if you are in the middle of another rebase."),
            Class::InProgress
        );
        assert_eq!(classify("fatal: You have not concluded your merge (MERGE_HEAD exists)."), Class::InProgress);
    }

    #[test]
    fn classifies_other_failures() {
        let rejected = "To ../origin.git\n ! [rejected]        main -> main (fetch first)\nerror: failed to push some refs to '../origin.git'\nhint: Updates were rejected because the remote contains work that you do\n";
        assert_eq!(err(rejected), Error::Failed("The remote has changes you don't have yet. Pull first.".into()));
        assert!(matches!(err("*** Please tell me who you are.\n\nRun\n\n  git config --global user.email"), Error::Failed(m) if m.contains("name and email")));
        assert_eq!(err("hint: something\nfatal: bad revision 'x'\nhint: more"), Error::Failed("Bad revision 'x'.".into()));
        assert_eq!(err(""), Error::Failed("Git failed.".into()));
    }

    #[test]
    fn display_is_short() {
        assert_eq!(
            Error::Conflict { files: vec![PathBuf::from("/n/a b.md")] }.to_string(),
            "Conflict in a b.md."
        );
        assert_eq!(
            Error::InProgress(Operation::Rebase).to_string(),
            "A rebase is in progress. Continue or abort it first."
        );
        assert_eq!(Error::Network("can't reach the server".into()).to_string(), "Network error: can't reach the server.");
    }
}
