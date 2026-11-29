//! Git support for Washi's notes folder, driven through the `git` CLI so the
//! user's credentials, SSH agent, hooks and config just work.
//!
//! Every call blocks (the app runs them on a background thread) and never
//! waits for input: stdin is null, `GIT_TERMINAL_PROMPT=0`, editors exit at
//! once, ssh runs with `BatchMode=yes` (unless the user configured their own
//! ssh command), and a call that runs too long is killed with its whole
//! process group: network calls after [`NETWORK_IDLE_TIMEOUT`] without
//! progress output (or [`NETWORK_TOTAL_TIMEOUT`] in all), local ones after
//! [`LOCAL_TIMEOUT`].
//!
//! ```no_run
//! let repo = git::Repo::discover("/Users/me/Notes".as_ref()).unwrap();
//! let status = repo.status()?;
//! let outcome = repo.sync(&git::default_commit_message(&status))?;
//! println!("{}", outcome.summary); // "Committed 2 files, pulled 1 commit, pushed 1 commit"
//! # Ok::<(), git::Error>(())
//! ```

mod error;
mod run;
mod status;
#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub use error::Error;
pub use run::{LOCAL_TIMEOUT, NETWORK_IDLE_TIMEOUT, NETWORK_TOTAL_TIMEOUT};
pub use status::{FileState, Operation, Status};

use error::Class;
use run::{Kind, Output};
use status::bytes_to_path;

/// Whether a usable git binary was found.
pub fn git_available() -> bool {
    run::git_binary().is_some()
}

/// What a successful operation did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// One short human line, e.g. "Pushed 2 commits" or "Already up to date".
    pub summary: String,
    /// git's combined output (progress meters collapsed), for a details view.
    pub output: String,
    /// Whether anything changed (a commit was made, commits arrived or left,
    /// an operation finished); `false` for "nothing to commit" and friends.
    pub changed: bool,
}

/// One entry of the history list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub short_hash: String,
    pub subject: String,
    pub author: String,
    /// English, e.g. "2 hours ago"; use [`Commit::time`] to localize.
    pub relative_date: String,
    /// Author time, seconds since the Unix epoch.
    pub time: i64,
}

/// A git working tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    root: PathBuf,
    paths: GitPaths,
}

/// Marker files of operations in progress (from `git rev-parse --git-path`,
/// so linked worktrees work).
#[derive(Debug, Clone, PartialEq, Eq)]
struct GitPaths {
    rebase_merge: PathBuf,
    rebase_apply: PathBuf,
    merge_head: PathBuf,
    cherry_pick_head: PathBuf,
    revert_head: PathBuf,
}

const SSH_COMMAND: &str = "ssh -o BatchMode=yes -o ConnectTimeout=20";

impl Repo {
    /// The repository containing `path` (a file or folder at any depth), or
    /// `None` when there is none or git is missing.
    ///
    /// [`Repo::root`] is expressed in the same terms as `path` (symlinks such
    /// as `/var` → `/private/var` are not resolved), so absolute paths in
    /// [`Status::files`] compare equal to the paths the caller lists.
    pub fn discover(path: &Path) -> Option<Repo> {
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().ok()?.join(path)
        };
        let dir = abs.ancestors().find(|p| p.is_dir())?.to_path_buf();
        let out = run::run(&dir, ["rev-parse", "--show-toplevel"], Kind::Read, &[]).ok()?;
        if !out.success {
            return None;
        }
        let top = bytes_to_path(trim_newline(&out.stdout));
        if top.as_os_str().is_empty() {
            return None;
        }
        let root = caller_root(&dir, &top);

        let names = ["rebase-merge", "rebase-apply", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"];
        let mut args = vec!["rev-parse"];
        for name in names {
            args.extend(["--git-path", name]);
        }
        let out = run::run(&root, args, Kind::Read, &[]).ok()?;
        if !out.success {
            return None;
        }
        // Relative results are relative to the directory git ran in.
        let mut paths = out
            .stdout
            .split(|&b| b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| root.join(bytes_to_path(line)));
        let paths = GitPaths {
            rebase_merge: paths.next()?,
            rebase_apply: paths.next()?,
            merge_head: paths.next()?,
            cherry_pick_head: paths.next()?,
            revert_head: paths.next()?,
        };
        Some(Repo { root, paths })
    }

    /// The top folder of the working tree.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The operation in progress, if any. Cheap: only checks marker files.
    pub fn operation(&self) -> Option<Operation> {
        let p = &self.paths;
        if p.rebase_merge.is_dir() || (p.rebase_apply.is_dir() && !p.rebase_apply.join("applying").exists()) {
            Some(Operation::Rebase)
        } else if p.merge_head.is_file() {
            Some(Operation::Merge)
        } else if p.cherry_pick_head.is_file() {
            Some(Operation::CherryPick)
        } else if p.revert_head.is_file() {
            Some(Operation::Revert)
        } else {
            None
        }
    }

    /// Branch, upstream, ahead/behind, changed files, operation in progress.
    /// Local only (ahead/behind are as of the last fetch); takes no locks.
    pub fn status(&self) -> Result<Status, Error> {
        let out = self.check(self.git(
            ["status", "--porcelain=v2", "--branch", "-z", "--untracked-files=all"],
            Kind::Read,
        )?)?;
        let mut status = status::parse_porcelain_v2(&out.stdout, &self.root);
        status.operation = self.operation();
        status.has_remote = !self.remotes()?.is_empty();
        Ok(status)
    }

    /// Stages everything (`git add -A`) and commits it. An empty `message`
    /// uses [`default_commit_message`]. Nothing to commit is `Ok` with
    /// `changed == false`.
    pub fn commit_all(&self, message: &str) -> Result<Outcome, Error> {
        self.ensure_idle()?;
        let status = self.status()?;
        Ok(match self.commit_changes(&status, message)? {
            Some((files, output)) => Outcome {
                summary: format!("Committed {}", plural(files, "file")),
                output,
                changed: true,
            },
            None => Outcome {
                summary: "Nothing to commit".into(),
                output: String::new(),
                changed: false,
            },
        })
    }

    /// `git pull --rebase --autostash`. Without an upstream it pulls the
    /// same-named branch from `origin` (or the only remote) if that exists.
    /// A conflict leaves the rebase in progress and returns [`Error::Conflict`].
    pub fn pull(&self) -> Result<Outcome, Error> {
        self.ensure_idle()?;
        let status = self.status()?;
        let pulled = self.pull_changes(&status)?;
        Ok(Outcome {
            summary: match pulled.commits {
                0 => "Already up to date".into(),
                n => format!("Pulled {}", plural(n as usize, "commit")),
            },
            output: pulled.output,
            changed: pulled.changed,
        })
    }

    /// `git push`; without an upstream, `git push -u origin <branch>` (or the
    /// only remote, if it isn't called origin).
    pub fn push(&self) -> Result<Outcome, Error> {
        self.ensure_idle()?;
        let status = self.status()?;
        let pushed = self.push_changes(&status)?;
        Ok(Outcome {
            summary: capitalize(&pushed.summary()),
            output: pushed.output,
            changed: !pushed.up_to_date,
        })
    }

    /// Commit (if there are changes), pull, push; stops at the first problem.
    /// Without a remote it only commits.
    pub fn sync(&self, message: &str) -> Result<Outcome, Error> {
        self.ensure_idle()?;
        let status = self.status()?;
        let mut parts = Vec::new();
        let mut output = Vec::new();
        let mut changed = false;
        if let Some((files, out)) = self.commit_changes(&status, message)? {
            parts.push(format!("committed {}", plural(files, "file")));
            output.push(out);
            changed = true;
        }
        if !status.has_remote {
            let done = if parts.is_empty() { "nothing to commit".to_string() } else { parts.join(", ") };
            return Ok(Outcome {
                summary: capitalize(&format!("{done} (no remote to sync with)")),
                output: output.join("\n"),
                changed,
            });
        }

        let pulled = self.pull_changes(&self.status()?)?;
        if pulled.commits > 0 {
            parts.push(format!("pulled {}", plural(pulled.commits as usize, "commit")));
        }
        changed |= pulled.changed;
        output.push(pulled.output);

        let status = self.status()?;
        if status.upstream.is_none() || status.ahead > 0 {
            let pushed = self.push_changes(&status)?;
            if !pushed.up_to_date {
                parts.push(pushed.summary());
                changed = true;
            }
            output.push(pushed.output);
        }
        Ok(Outcome {
            summary: if parts.is_empty() {
                "Already up to date".into()
            } else {
                capitalize(&parts.join(", "))
            },
            output: output.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n"),
            changed,
        })
    }

    /// `git fetch`: updates ahead/behind without touching files.
    pub fn fetch(&self) -> Result<Outcome, Error> {
        let before = self.status()?;
        if !before.has_remote {
            return Err(no_remote());
        }
        let out = self.check(self.git_net(["fetch", "--progress"])?)?;
        let after = self.status()?;
        Ok(Outcome {
            summary: match after.behind {
                0 => "Already up to date".into(),
                n => format!("{} to pull", plural(n as usize, "new commit")),
            },
            output: out.text(),
            changed: after.behind != before.behind,
        })
    }

    /// Finishes the operation in progress after the user resolved the
    /// conflicts: refuses with [`Error::Conflict`] while conflicted files still
    /// contain conflict markers, otherwise stages all changes (`add -A`, so
    /// edits made meanwhile go into the commit being replayed) and runs
    /// `rebase --continue` (skipping a commit that became empty), `commit
    /// --no-edit` for a merge, or `cherry-pick`/`revert --continue`. The next
    /// commit of a rebase may stop on a conflict again.
    pub fn continue_operation(&self) -> Result<Outcome, Error> {
        let op = self
            .operation()
            .ok_or_else(|| Error::Failed("There's nothing to continue.".into()))?;
        let status = self.status()?;
        let unresolved: Vec<PathBuf> = status
            .conflicts()
            .into_iter()
            .filter(|path| has_conflict_markers(path))
            .collect();
        if !unresolved.is_empty() {
            return Err(Error::Conflict { files: unresolved });
        }
        if !status.is_clean() {
            self.check(self.git(["add", "-A"], Kind::Local)?)?;
        }
        let (args, skip): (&[&str], Option<&[&str]>) = match op {
            Operation::Rebase => (&["rebase", "--continue"], Some(&["rebase", "--skip"])),
            Operation::Merge => (&["commit", "--no-edit"], None),
            Operation::CherryPick => (&["cherry-pick", "--continue"], Some(&["cherry-pick", "--skip"])),
            Operation::Revert => (&["revert", "--continue"], Some(&["revert", "--skip"])),
        };
        let mut out = self.git(args, Kind::Local)?;
        if let Some(skip) = skip
            && !out.success
            && is_empty_commit_message(&out.text())
        {
            out = self.git(skip, Kind::Local)?;
        }
        let out = self.check_autostash(self.check(out)?)?;
        Ok(Outcome {
            summary: capitalize(&format!("{op} completed")),
            output: out.text(),
            changed: true,
        })
    }

    /// Aborts the operation in progress, restoring the state before it
    /// (including changes the pull autostashed).
    pub fn abort_operation(&self) -> Result<Outcome, Error> {
        let op = self
            .operation()
            .ok_or_else(|| Error::Failed("There's nothing to abort.".into()))?;
        let args = match op {
            Operation::Rebase => ["rebase", "--abort"],
            Operation::Merge => ["merge", "--abort"],
            Operation::CherryPick => ["cherry-pick", "--abort"],
            Operation::Revert => ["revert", "--abort"],
        };
        let out = self.check(self.git(args, Kind::Local)?)?;
        Ok(Outcome {
            summary: capitalize(&format!("{op} aborted")),
            output: out.text(),
            changed: true,
        })
    }

    /// [`Repo::continue_operation`] when a rebase is in progress.
    pub fn rebase_continue(&self) -> Result<Outcome, Error> {
        self.expect_operation(Operation::Rebase)?;
        self.continue_operation()
    }

    /// `git rebase --abort`.
    pub fn rebase_abort(&self) -> Result<Outcome, Error> {
        self.expect_operation(Operation::Rebase)?;
        self.abort_operation()
    }

    /// `git merge --abort`.
    pub fn merge_abort(&self) -> Result<Outcome, Error> {
        self.expect_operation(Operation::Merge)?;
        self.abort_operation()
    }

    /// The last `n` commits on HEAD, newest first (empty before the first commit).
    pub fn last_commits(&self, n: usize) -> Result<Vec<Commit>, Error> {
        if n == 0 || self.rev("HEAD").is_none() {
            return Ok(Vec::new());
        }
        let out = self.check(self.git(
            [
                "log",
                &format!("-n{n}"),
                "-z",
                "--no-show-signature",
                "--format=%H%x1f%h%x1f%an%x1f%ar%x1f%at%x1f%s",
            ],
            Kind::Read,
        )?)?;
        let text = out.stdout_str();
        Ok(text
            .split('\0')
            .filter_map(|record| {
                let f: Vec<&str> = record.trim_start_matches('\n').splitn(6, '\x1f').collect();
                let [hash, short_hash, author, relative_date, time, subject] = f[..] else {
                    return None;
                };
                Some(Commit {
                    hash: hash.into(),
                    short_hash: short_hash.into(),
                    subject: subject.into(),
                    author: author.into(),
                    relative_date: relative_date.into(),
                    time: time.parse().unwrap_or(0),
                })
            })
            .collect())
    }

    // --- steps shared by the public operations ---------------------------

    /// `Some((files, output))` when a commit was made.
    fn commit_changes(&self, status: &Status, message: &str) -> Result<Option<(usize, String)>, Error> {
        if status.is_clean() {
            return Ok(None);
        }
        let conflicts = status.conflicts();
        if !conflicts.is_empty() {
            return Err(Error::Conflict { files: conflicts });
        }
        let message = match message.trim() {
            "" => default_commit_message(status),
            m => m.to_string(),
        };
        self.check(self.git(["add", "-A"], Kind::Local)?)?;
        let staged = self.check(self.git(["diff", "--cached", "--name-only", "-z"], Kind::Read)?)?;
        let files = staged.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()).count();
        if files == 0 {
            return Ok(None);
        }
        let out = self.check(self.git(["commit", "-m", &message], Kind::Local)?)?;
        Ok(Some((files, out.text())))
    }

    fn pull_changes(&self, status: &Status) -> Result<Pulled, Error> {
        let branch = require_branch(status)?;
        if !status.has_remote {
            return Err(no_remote());
        }
        let head_before = self.rev("HEAD");
        let remote = match status.upstream {
            Some(_) => None,
            None => Some(self.default_remote()?),
        };
        let mut args = vec!["pull", "--rebase", "--autostash", "--progress"];
        let tracking = match &remote {
            None => "@{upstream}".to_string(),
            Some(remote) => {
                args.extend([remote.as_str(), branch]);
                format!("refs/remotes/{remote}/{branch}")
            }
        };
        let out = self.git_net(&args)?;
        let text = out.text();
        if !out.success
            && (text.contains("couldn't find remote ref") || text.contains("no such ref was fetched"))
        {
            // The branch hasn't been pushed yet: nothing to pull.
            return Ok(Pulled { commits: 0, changed: false, output: String::new() });
        }
        let out = self.check_autostash(self.check(out)?)?;
        let commits = match (self.rev(&tracking), &head_before) {
            (Some(after), Some(before)) => self.count(&[&format!("{before}..{after}")]),
            (Some(after), None) => self.count(&[&after]),
            (None, _) => 0,
        };
        Ok(Pulled {
            commits,
            changed: self.rev("HEAD") != head_before,
            output: out.text(),
        })
    }

    fn push_changes(&self, status: &Status) -> Result<Pushed, Error> {
        let branch = require_branch(status)?;
        if !status.has_remote {
            return Err(no_remote());
        }
        if self.rev("HEAD").is_none() {
            return Ok(Pushed { commits: 0, published: None, up_to_date: true, output: String::new() });
        }
        let (out, commits, published) = if status.upstream.is_some() {
            (self.git_net(["push", "--progress"])?, status.ahead, None)
        } else {
            let remote = self.default_remote()?;
            let commits = self.count(&["HEAD", "--not", &format!("--remotes={remote}")]);
            let out = self.git_net(["push", "--progress", "-u", &remote, branch])?;
            (out, commits, Some(branch.to_string()))
        };
        let out = self.check(out)?;
        let text = out.text();
        Ok(Pushed {
            commits,
            published,
            up_to_date: text.contains("Everything up-to-date"),
            output: text,
        })
    }

    // --- plumbing ----------------------------------------------------------

    fn git<I, S>(&self, args: I, kind: Kind) -> Result<Output, Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        run::run(&self.root, args, kind, &[])
    }

    fn git_net<I, S>(&self, args: I) -> Result<Output, Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args: Vec<OsString> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
        match self.ssh_command() {
            Some(cmd) => run::run(&self.root, args, Kind::Network, &[("GIT_SSH_COMMAND", cmd)]),
            None => run::run(&self.root, args, Kind::Network, &[]),
        }
    }

    /// Our batch-mode ssh, unless the user chose an ssh command themselves.
    fn ssh_command(&self) -> Option<&'static str> {
        if std::env::var_os("GIT_SSH_COMMAND").is_some() || std::env::var_os("GIT_SSH").is_some() {
            return None;
        }
        match self.git(["config", "--get", "core.sshCommand"], Kind::Read) {
            Ok(out) if out.success && !out.stdout_str().trim().is_empty() => None,
            _ => Some(SSH_COMMAND),
        }
    }

    fn check(&self, out: Output) -> Result<Output, Error> {
        if out.success { Ok(out) } else { Err(self.error_from(&out)) }
    }

    /// A pull/continue can succeed and still fail to re-apply the autostash.
    fn check_autostash(&self, out: Output) -> Result<Output, Error> {
        if out.text().contains("Applying autostash resulted in conflicts") {
            Err(self.error_from(&out))
        } else {
            Ok(out)
        }
    }

    fn error_from(&self, out: &Output) -> Error {
        if out.timed_out {
            return match out.kind {
                Kind::Network => Error::Network("the server didn't respond in time".into()),
                _ => Error::Failed("Git took too long and was stopped.".into()),
            };
        }
        match error::classify(&out.text()) {
            Class::Conflict => Error::Conflict { files: self.conflict_files() },
            Class::InProgress => Error::InProgress(self.operation().unwrap_or(Operation::Rebase)),
            Class::Error(Error::Failed(msg)) => {
                // Stopped on conflicts but said so in words we don't know.
                let files = if self.operation().is_some() { self.conflict_files() } else { Vec::new() };
                if files.is_empty() { Error::Failed(msg) } else { Error::Conflict { files } }
            }
            Class::Error(e) => e,
        }
    }

    fn conflict_files(&self) -> Vec<PathBuf> {
        self.status().map(|s| s.conflicts()).unwrap_or_default()
    }

    fn ensure_idle(&self) -> Result<(), Error> {
        match self.operation() {
            Some(op) => Err(Error::InProgress(op)),
            None => Ok(()),
        }
    }

    fn expect_operation(&self, expected: Operation) -> Result<(), Error> {
        if self.operation() == Some(expected) {
            Ok(())
        } else {
            Err(Error::Failed(format!("No {expected} is in progress.")))
        }
    }

    fn remotes(&self) -> Result<Vec<String>, Error> {
        let out = self.check(self.git(["remote"], Kind::Read)?)?;
        Ok(out.stdout_str().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
    }

    /// `origin`, or the only remote when there is exactly one.
    fn default_remote(&self) -> Result<String, Error> {
        let remotes = self.remotes()?;
        if remotes.iter().any(|r| r == "origin") {
            return Ok("origin".into());
        }
        match remotes.as_slice() {
            [only] => Ok(only.clone()),
            [] => Err(no_remote()),
            _ => Err(Error::Failed(
                "This branch has no upstream branch, and there's no remote named origin.".into(),
            )),
        }
    }

    fn rev(&self, name: &str) -> Option<String> {
        let out = self.git(["rev-parse", "--verify", "-q", name], Kind::Read).ok()?;
        let rev = out.stdout_str().trim().to_string();
        (out.success && !rev.is_empty()).then_some(rev)
    }

    fn count(&self, args: &[&str]) -> u32 {
        let mut all = vec!["rev-list", "--count"];
        all.extend_from_slice(args);
        self.git(all, Kind::Read)
            .ok()
            .filter(|out| out.success)
            .and_then(|out| out.stdout_str().trim().parse().ok())
            .unwrap_or(0)
    }
}

struct Pulled {
    commits: u32,
    changed: bool,
    output: String,
}

struct Pushed {
    commits: u32,
    /// Set when the branch was pushed for the first time.
    published: Option<String>,
    up_to_date: bool,
    output: String,
}

impl Pushed {
    /// Lower-case, for joining into a sync summary.
    fn summary(&self) -> String {
        match (&self.published, self.commits) {
            _ if self.up_to_date => "already up to date".into(),
            (Some(branch), 0) => format!("published branch {branch}"),
            (_, n) => format!("pushed {}", plural(n as usize, "commit")),
        }
    }
}

/// A commit message naming the changed files, e.g.
/// `"Update notes: a.md, b.md and 3 more"`.
pub fn default_commit_message(status: &Status) -> String {
    let names: Vec<String> = status
        .files
        .keys()
        .map(|path| {
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    match names.as_slice() {
        [] => "Update notes".into(),
        [a] => format!("Update notes: {a}"),
        [a, b] => format!("Update notes: {a} and {b}"),
        [a, b, c] => format!("Update notes: {a}, {b} and {c}"),
        [a, b, rest @ ..] => format!("Update notes: {a}, {b} and {} more", rest.len()),
    }
}

fn require_branch(status: &Status) -> Result<&str, Error> {
    status
        .branch
        .as_deref()
        .ok_or_else(|| Error::Failed("Not on a branch (detached HEAD).".into()))
}

fn no_remote() -> Error {
    Error::Failed("This repository has no remote.".into())
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn trim_newline(bytes: &[u8]) -> &[u8] {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    bytes.strip_suffix(b"\r").unwrap_or(bytes)
}

fn is_empty_commit_message(text: &str) -> bool {
    let lower = text.to_lowercase();
    ["nothing to commit", "no changes - did you forget", "is now empty", "allow-empty"]
        .iter()
        .any(|n| lower.contains(n))
}

/// Whether a file still has `<<<<<<<` … `>>>>>>>` conflict markers. (A
/// lone `=======` is a valid Markdown heading underline, so it doesn't count.)
fn has_conflict_markers(path: &Path) -> bool {
    let Ok(bytes) = fs::read(path) else { return false };
    let is_marker = |line: &[u8], marker: &[u8]| {
        line.strip_prefix(marker)
            .is_some_and(|rest| rest.is_empty() || rest[0] == b' ' || rest[0] == b'\r')
    };
    let mut open = false;
    for line in bytes.split(|&b| b == b'\n') {
        if is_marker(line, b"<<<<<<<") {
            open = true;
        } else if open && is_marker(line, b">>>>>>>") {
            return true;
        }
    }
    false
}

/// `dir` minus the part below the work-tree top, so the root keeps the
/// caller's spelling (git reports the symlink-resolved path).
fn caller_root(dir: &Path, top: &Path) -> PathBuf {
    let fallback = top.to_path_buf();
    let (Ok(canon_dir), Ok(canon_top)) = (fs::canonicalize(dir), fs::canonicalize(top)) else {
        return fallback;
    };
    let Ok(rel) = canon_dir.strip_prefix(&canon_top) else {
        return fallback;
    };
    if dir.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
        return fallback;
    }
    let mut root = dir;
    for _ in 0..rel.components().count() {
        match root.parent() {
            Some(parent) => root = parent,
            None => return fallback,
        }
    }
    if fs::canonicalize(root).ok().as_deref() == Some(canon_top.as_path()) {
        root.to_path_buf()
    } else {
        fallback
    }
}
