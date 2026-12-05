//! Git sync for Washi's notes folder without a `git` binary, built on
//! libgit2, for iOS (where `crates/git`, which drives the git CLI, can't run).
//!
//! Remotes are reached over HTTPS with a username and a personal access token,
//! or over SSH with a key ([`Credentials`], [`generate_ssh_key`]). Local paths
//! and `file://` URLs work too (used by the tests). [`github`] signs in to
//! GitHub and lists or creates repositories. Every call blocks; run them on a background
//! thread. Servers that don't connect within 30 s or stop answering for 2 min
//! fail the call with [`Error::Network`].
//!
//! [`sync`] is the one-button operation: it commits everything, brings in the
//! remote's commits and pushes. It never stops halfway on a conflict: when
//! both sides changed the same file, the local version stays in place and the
//! remote one is saved next to it as `<name> (conflict <hash>).<ext>`, so
//! nothing is lost and the user can reconcile the two at leisure.
//!
//! ```no_run
//! use std::path::Path;
//! let creds = gitsync::Credentials { username: "me".into(), token: "ghp_…".into(), ..Default::default() };
//! let author = gitsync::Author { name: "Me".into(), email: "me@example.com".into() };
//! let dir = Path::new("/path/to/Notes");
//! if !gitsync::is_repo(dir) {
//!     gitsync::clone("https://github.com/me/notes.git", None, dir, &creds, |_progress| {})?;
//! }
//! let outcome = gitsync::sync(dir, &creds, &author)?;
//! println!("{}", outcome.summary); // "Committed 2 files, pulled 1 commit, pushed 2 commits"
//! # Ok::<(), gitsync::Error>(())
//! ```

mod error;
pub mod github;
mod merge;
mod net;
mod ssh;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use git2::build::CheckoutBuilder;
use git2::{BranchType, IndexAddOption, Oid, Repository, RepositoryState, Signature, Status as FileStatus, StatusOptions};

pub use error::Error;
pub use ssh::{SshKey, generate_ssh_key, is_ssh_url, looks_like_private_key, ssh_key_is_encrypted, ssh_public_key};

use merge::bytes_to_path;
use net::{Auth, Pushed};

/// How to log in to the remote. Over HTTPS, hosts like GitHub and GitLab
/// take any user name with a personal access token; both may be empty for
/// remotes that need no login. Over SSH, the key is used.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Credentials {
    pub username: String,
    pub token: String,
    pub ssh: Option<SshKey>,
    /// A file of SSH host keys seen before (`host fingerprint` lines): a
    /// server not in it is trusted on first contact and added; one whose key
    /// changed is refused ([`Error::HostKey`]). GitHub, GitLab and Bitbucket
    /// are checked against their published keys instead. Without the file
    /// every other server is trusted.
    pub known_hosts: Option<std::path::PathBuf>,
}

/// Who commits are attributed to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Author {
    pub name: String,
    pub email: String,
}

/// Progress of a [`clone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// Downloading objects: `objects` of `total` so far, `bytes` in all.
    Receiving { objects: usize, total: usize, bytes: usize },
    /// Download finished; resolving deltas.
    Resolving { deltas: usize, total: usize },
    /// Writing files: `files` of `total`.
    CheckingOut { files: usize, total: usize },
}

/// Uncommitted changes in the working tree, as [`sync`] would commit them
/// (ignored files don't count).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// The current branch, also before its first commit; `None` when HEAD is
    /// detached.
    pub branch: Option<String>,
    /// Tracked files whose content changed.
    pub modified: usize,
    /// Files git doesn't track yet.
    pub new: usize,
    /// Tracked files that were deleted.
    pub deleted: usize,
    /// All of the above, relative to the repository folder, sorted.
    pub files: Vec<PathBuf>,
}

impl Status {
    /// Number of changed files.
    pub fn total(&self) -> usize {
        self.modified + self.new + self.deleted
    }

    /// Nothing to commit.
    pub fn is_clean(&self) -> bool {
        self.total() == 0
    }
}

/// What a [`sync`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Files in the commit of local changes (0: nothing to commit).
    pub committed: usize,
    /// Commits that came from the remote.
    pub pulled: usize,
    /// Commits sent to the remote (the merge commit included, if any).
    pub pushed: usize,
    /// Files changed on both sides (absolute paths). Each still holds the
    /// local version; the remote version is next to it as
    /// `<stem> (conflict <hash>).<ext>`. When the other side deleted the file
    /// (or this side did), the changed version was kept.
    pub conflicts: Vec<PathBuf>,
    /// One short English line, e.g. "Committed 2 files, pulled 1 commit,
    /// pushed 2 commits" or "Already up to date".
    pub summary: String,
}

/// Trust the CA certificates in `pem` (any number of PEM blocks, text
/// between them is skipped) for HTTPS remotes. For Android, whose OpenSSL
/// can't read files and doesn't know the system's trust store; call it once,
/// before the first clone or sync. Gives how many certificates were added.
#[cfg(target_os = "android")]
pub fn use_certificates(pem: &[u8]) -> Result<usize, Error> {
    use std::ptr;
    libgit2_sys::init();
    let mut added = 0;
    // SAFETY: the BIO reads `pem` only while it's borrowed here; each X509 is
    // freed after libgit2's store takes its own reference.
    unsafe {
        let bio = openssl_sys::BIO_new_mem_buf(pem.as_ptr().cast(), pem.len() as _);
        if bio.is_null() {
            return Err(Error::other("Couldn't read the certificates."));
        }
        loop {
            let cert = openssl_sys::PEM_read_bio_X509(bio, ptr::null_mut(), None, ptr::null_mut());
            if cert.is_null() {
                break;
            }
            let rc = libgit2_sys::git_libgit2_opts(libgit2_sys::GIT_OPT_ADD_SSL_X509_CERT as std::ffi::c_int, cert);
            openssl_sys::X509_free(cert);
            if rc == 0 {
                added += 1;
            }
        }
        openssl_sys::BIO_free_all(bio);
        // The reader ends with "no start line"; that's not an error.
        openssl_sys::ERR_clear_error();
    }
    if added == 0 {
        return Err(Error::other("No certificates were added."));
    }
    Ok(added)
}

/// Clones `url` into `dest`, which must be empty or not exist, and checks
/// out `branch` (default: the remote's default branch).
///
/// An empty remote gives an empty repository on `branch` (default `main`)
/// with `origin` set up; the first [`sync`] publishes it. On failure `dest`
/// is left as it was (removed if this call created it).
pub fn clone(
    url: &str,
    branch: Option<&str>,
    dest: &Path,
    creds: &Credentials,
    mut progress: impl FnMut(Progress),
) -> Result<(), Error> {
    net::init();
    let existed = dest.exists();
    if existed && (!dest.is_dir() || fs::read_dir(dest)?.next().is_some()) {
        return Err(Error::other("The folder to clone into isn't empty."));
    }
    fs::create_dir_all(dest)?;
    let result = clone_into(url, branch, dest, creds, &mut progress);
    if result.is_err() {
        if existed {
            for entry in fs::read_dir(dest).into_iter().flatten().flatten() {
                let path = entry.path();
                let _ = if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
            }
        } else {
            let _ = fs::remove_dir_all(dest);
        }
    }
    result
}

fn clone_into(
    url: &str,
    branch: Option<&str>,
    dest: &Path,
    creds: &Credentials,
    progress: &mut dyn FnMut(Progress),
) -> Result<(), Error> {
    let repo = Repository::init(dest)?;
    repo.remote("origin", url)?;
    let auth = Auth::new(creds);
    let progress = RefCell::new(progress);
    let heads = net::fetch_all(&repo, "origin", &auth, &progress)?;

    let branch = match branch {
        Some(b) => b.to_string(),
        None => heads
            .default
            .clone()
            .or_else(|| {
                ["main", "master"]
                    .into_iter()
                    .find(|b| heads.branches.iter().any(|(name, _)| name == b))
                    .map(String::from)
            })
            .or_else(|| heads.branches.first().map(|(name, _)| name.clone()))
            .unwrap_or_else(|| "main".into()),
    };
    let head_ref = format!("refs/heads/{branch}");
    if heads.branches.is_empty() {
        repo.set_head(&head_ref)?;
        return Ok(());
    }
    let Some(&(_, oid)) = heads.branches.iter().find(|(name, _)| *name == branch) else {
        return Err(Error::other(format!("The remote has no branch named “{branch}”.")));
    };
    let commit = repo.find_commit(oid)?;
    let mut local = repo.branch(&branch, &commit, true)?;
    local.set_upstream(Some(&format!("origin/{branch}")))?;
    repo.set_head(&head_ref)?;
    let mut checkout = CheckoutBuilder::new();
    checkout.force().progress(|_path, files, total| {
        (progress.borrow_mut())(Progress::CheckingOut { files, total });
    });
    repo.checkout_head(Some(&mut checkout))?;
    Ok(())
}

/// Whether `dir` is the top folder of a git working tree.
pub fn is_repo(dir: &Path) -> bool {
    open(dir).is_ok()
}

/// The URL of the remote [`sync`] uses (`origin`, or the only remote).
pub fn remote_url(dir: &Path) -> Option<String> {
    let repo = open(dir).ok()?;
    let name = net::default_remote(&repo)?;
    let remote = repo.find_remote(&name).ok()?;
    remote.url().ok().map(String::from)
}

/// The current branch (also before its first commit); `None` when `dir`
/// isn't a repository or HEAD is detached.
pub fn current_branch(dir: &Path) -> Option<String> {
    branch_name(&open(dir).ok()?)
}

/// The uncommitted changes in `dir`.
pub fn status(dir: &Path) -> Result<Status, Error> {
    let repo = open(dir)?;
    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .exclude_submodules(true);
    let mut status = Status { branch: branch_name(&repo), ..Status::default() };
    for entry in repo.statuses(Some(&mut opts))?.iter() {
        let s = entry.status();
        if s.intersects(FileStatus::WT_NEW | FileStatus::INDEX_NEW) && !s.contains(FileStatus::WT_DELETED) {
            status.new += 1;
        } else if s.intersects(FileStatus::WT_DELETED | FileStatus::INDEX_DELETED) {
            status.deleted += 1;
        } else if s.is_ignored() || s.is_empty() {
            continue;
        } else {
            status.modified += 1;
        }
        status.files.push(bytes_to_path(entry.path_bytes()));
    }
    status.files.sort();
    Ok(status)
}

/// Commits all changes, merges the remote's, and pushes.
///
/// 1. Stages everything (new, changed and deleted files; `.gitignore`d
///    files stay out) and commits it as `author`, with a message naming the
///    files ("Update notes: a.md, b.md and 3 more").
/// 2. Fetches the current branch from `origin` (or the only remote).
/// 3. Fast-forwards to it, or merges it (see [`Outcome::conflicts`] for how
///    conflicts are settled) and commits the merge.
/// 4. Pushes. If someone pushed in the meantime, fetches, merges and pushes
///    once more.
///
/// Works on an empty remote (the first sync publishes the branch) and in a
/// repository without commits. Without a remote it only commits.
pub fn sync(dir: &Path, creds: &Credentials, author: &Author) -> Result<Outcome, Error> {
    net::init();
    let repo = open(dir)?;
    if repo.state() != RepositoryState::Clean {
        return Err(Error::other(
            "A merge or rebase is in progress in this folder. Finish or abort it with git on a computer.",
        ));
    }
    let branch = branch_name(&repo)
        .ok_or_else(|| Error::other("The folder isn't on a branch (detached HEAD)."))?;
    let sig = signature(&repo, author)?;
    let mut outcome = Outcome { committed: commit_all(&repo, &sig)?, ..Outcome::default() };

    let Some(remote) = net::default_remote(&repo) else {
        outcome.summary = summary(&outcome, Some("no remote to sync with"));
        return Ok(outcome);
    };
    let auth = Auth::new(creds);
    let mut conflicts = Vec::new();
    for attempt in 0..2 {
        let theirs = net::fetch_branch(&repo, &remote, &branch, &auth)?;
        let mut ours = head_commit(&repo);
        if let Some(theirs) = theirs {
            let merged = merge::integrate(&repo, &branch, ours, theirs, &sig, &remote)?;
            outcome.pulled += merged.pulled;
            conflicts.extend(merged.conflicts);
            ours = head_commit(&repo);
        }
        let Some(ours) = ours.filter(|&ours| Some(ours) != theirs) else {
            break; // nothing to push: up to date, or no commits at all
        };
        let pushing = match theirs {
            Some(theirs) => merge::count_commits(&repo, ours, Some(theirs))?,
            None => count_unpublished(&repo, ours, &remote)?,
        };
        match net::push_branch(&repo, &remote, &branch, &auth)? {
            Pushed::Done => {
                outcome.pushed += pushing;
                repo.reference(&format!("refs/remotes/{remote}/{branch}"), ours, true, "sync: push")?;
                if let Ok(mut local) = repo.find_branch(&branch, BranchType::Local) {
                    let _ = local.set_upstream(Some(&format!("{remote}/{branch}")));
                }
                break;
            }
            Pushed::Rejected if attempt == 0 => continue,
            Pushed::Rejected => {
                return Err(Error::other(
                    "The remote changed again while syncing. Sync again in a moment.",
                ));
            }
        }
    }
    conflicts.sort();
    conflicts.dedup();
    outcome.conflicts = conflicts.iter().map(|p| dir.join(p)).collect();
    outcome.summary = summary(&outcome, None);
    Ok(outcome)
}

/// A commit message naming the changed files, e.g.
/// `"Update notes: a.md, b.md and 3 more"` (as Washi's desktop app writes).
pub fn commit_message(files: &[PathBuf]) -> String {
    let names: Vec<String> = files
        .iter()
        .map(|path| path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned())
        .collect();
    match names.as_slice() {
        [] => "Update notes".into(),
        [a] => format!("Update notes: {a}"),
        [a, b] => format!("Update notes: {a} and {b}"),
        [a, b, c] => format!("Update notes: {a}, {b} and {c}"),
        [a, b, rest @ ..] => format!("Update notes: {a}, {b} and {} more", rest.len()),
    }
}

// --- steps ------------------------------------------------------------------

fn open(dir: &Path) -> Result<Repository, Error> {
    match Repository::open(dir) {
        Ok(repo) if !repo.is_bare() => Ok(repo),
        _ => Err(Error::NotARepo),
    }
}

/// HEAD's branch name, also when the branch has no commits yet.
fn branch_name(repo: &Repository) -> Option<String> {
    let head = repo.find_reference("HEAD").ok()?;
    head.symbolic_target().ok()??.strip_prefix("refs/heads/").map(String::from)
}

fn head_commit(repo: &Repository) -> Option<Oid> {
    repo.head().ok()?.target()
}

/// Falls back to the repository's `user.name`/`user.email`, then to "Washi",
/// when the app has no author.
fn signature(repo: &Repository, author: &Author) -> Result<Signature<'static>, Error> {
    let config = repo.signature().ok();
    let pick = |given: &str, configured: Option<&str>, default: &str| {
        let given = given.trim();
        if !given.is_empty() {
            given.to_string()
        } else {
            configured.filter(|s| !s.trim().is_empty()).unwrap_or(default).to_string()
        }
    };
    let name = pick(&author.name, config.as_ref().and_then(|s| s.name().ok()), "Washi");
    let email = pick(&author.email, config.as_ref().and_then(|s| s.email().ok()), "washi@localhost");
    Ok(Signature::now(&name, &email)?)
}

/// Stages every change and commits it; returns the number of files.
fn commit_all(repo: &Repository, sig: &Signature<'_>) -> Result<usize, Error> {
    let mut index = repo.index()?;
    index.add_all(["*"], IndexAddOption::DEFAULT, None)?;
    index.update_all(["*"], None)?;
    index.write()?;
    let parent = match head_commit(repo) {
        Some(oid) => Some(repo.find_commit(oid)?),
        None => None,
    };
    let parent_tree = match &parent {
        Some(commit) => Some(commit.tree()?),
        None => None,
    };
    let diff = repo.diff_tree_to_index(parent_tree.as_ref(), Some(&index), None)?;
    let files: Vec<PathBuf> = diff
        .deltas()
        .filter_map(|d| d.new_file().path().or(d.old_file().path()).map(Path::to_path_buf))
        .collect();
    if files.is_empty() {
        return Ok(0);
    }
    let tree = repo.find_tree(index.write_tree()?)?;
    let parents: Vec<&git2::Commit<'_>> = parent.iter().collect();
    repo.commit(Some("HEAD"), sig, sig, &commit_message(&files), &tree, &parents)?;
    Ok(files.len())
}

/// Commits of `tip` that no branch of `remote` has (for a branch's first push).
fn count_unpublished(repo: &Repository, tip: Oid, remote: &str) -> Result<usize, Error> {
    let mut walk = repo.revwalk()?;
    walk.push(tip)?;
    walk.hide_glob(&format!("refs/remotes/{remote}/*"))?;
    Ok(walk.count())
}

fn summary(outcome: &Outcome, note: Option<&str>) -> String {
    let mut parts = Vec::new();
    if outcome.committed > 0 {
        parts.push(format!("committed {}", plural(outcome.committed, "file")));
    }
    if outcome.pulled > 0 {
        parts.push(format!("pulled {}", plural(outcome.pulled, "commit")));
    }
    if !outcome.conflicts.is_empty() {
        parts.push(format!("kept both versions of {}", plural(outcome.conflicts.len(), "file")));
    }
    if outcome.pushed > 0 {
        parts.push(format!("pushed {}", plural(outcome.pushed, "commit")));
    }
    let text = match (parts.is_empty(), note) {
        (true, None) => return "Already up to date".into(),
        (true, Some(note)) => format!("nothing to commit ({note})"),
        (false, None) => parts.join(", "),
        (false, Some(note)) => format!("{} ({note})", parts.join(", ")),
    };
    capitalize(&text)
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
