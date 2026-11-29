//! End-to-end tests against real temporary repositories with a local bare
//! "origin". They live inside the crate so the runner can add
//! [`HERMETIC_ENV`] under `cfg(test)`: the user's global config (signing,
//! hooks, default branch) must not leak in.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::run::{self, Kind, Limits};
use crate::{Error, FileState, Operation, Repo, Status, default_commit_message};

pub(crate) const HERMETIC_ENV: &[(&str, &str)] = &[
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_AUTHOR_NAME", "Washi Test"),
    ("GIT_AUTHOR_EMAIL", "test@washi.invalid"),
    ("GIT_COMMITTER_NAME", "Washi Test"),
    ("GIT_COMMITTER_EMAIL", "test@washi.invalid"),
];

/// Runs git for test setup; panics on failure.
fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(run::git_binary().expect("git is installed"))
        .arg("-C")
        .arg(dir)
        .args(["-c", "init.defaultBranch=main"])
        .args(args)
        .envs(HERMETIC_ENV.iter().copied())
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A temp dir holding a bare `origin.git` and clones of it.
struct World {
    tmp: TempDir,
}

impl World {
    fn new() -> World {
        let tmp = tempfile::tempdir().unwrap();
        sh(tmp.path(), &["init", "-q", "--bare", "origin.git"]);
        World { tmp }
    }

    fn origin(&self) -> PathBuf {
        self.tmp.path().join("origin.git")
    }

    fn clone(&self, name: &str) -> Repo {
        sh(self.tmp.path(), &["clone", "-q", "origin.git", name]);
        let repo = Repo::discover(&self.tmp.path().join(name)).expect("clone is a repo");
        assert_eq!(repo.root(), self.tmp.path().join(name), "root keeps the caller's spelling");
        repo
    }

    fn origin_commits(&self) -> u32 {
        sh(&self.origin(), &["rev-list", "--count", "main"]).parse().unwrap()
    }
}

fn write(repo: &Repo, rel: &str, content: &str) -> PathBuf {
    let path = repo.root().join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

fn read(repo: &Repo, rel: &str) -> String {
    fs::read_to_string(repo.root().join(rel)).unwrap()
}

#[test]
fn finds_git() {
    assert!(crate::git_available());
}

#[test]
fn status_reports_every_state() {
    let world = World::new();
    let a = world.clone("a");
    let st = a.status().unwrap();
    assert!(st.is_clean());
    assert_eq!(st.branch.as_deref(), Some("main"));
    assert_eq!(st.upstream, None);
    assert!(st.has_remote);
    assert_eq!(st.operation, None);

    write(&a, "keep.md", "keep\n");
    write(&a, "mod.md", "one\n");
    write(&a, "del.md", "bye\n");
    write(&a, "old name.md", "moving\n");
    a.commit_all("init").unwrap();

    let modified = write(&a, "mod.md", "two\n");
    fs::remove_file(a.root().join("del.md")).unwrap();
    sh(a.root(), &["mv", "old name.md", "new name.md"]);
    let untracked = write(&a, "заметки/черновик ёж.md", "привет\n");
    let added = write(&a, "staged new.md", "new\n");
    sh(a.root(), &["add", "staged new.md"]);

    let st = a.status().unwrap();
    let r = a.root();
    assert_eq!(st.state_of(&modified), Some(FileState::Modified));
    assert_eq!(st.state_of(&r.join("del.md")), Some(FileState::Deleted));
    assert_eq!(st.state_of(&r.join("new name.md")), Some(FileState::Renamed));
    assert_eq!(st.state_of(&r.join("old name.md")), None);
    assert_eq!(st.state_of(&untracked), Some(FileState::Untracked));
    assert_eq!(st.state_of(&added), Some(FileState::Added));
    assert_eq!(st.state_of(&r.join("keep.md")), None);
    assert_eq!(st.files.len(), 5);
    assert!(st.dir_has_changes(&r.join("заметки")));
    assert!(st.dir_has_changes(r));
    assert!(!st.is_clean());
    assert!(st.conflicts().is_empty());
}

#[test]
fn commit_all_commits_and_reports_nothing_to_commit() {
    let world = World::new();
    let a = world.clone("a");
    assert_eq!(a.last_commits(5).unwrap(), vec![], "no commits yet");

    write(&a, "a.md", "a\n");
    write(&a, "sub dir/b.md", "b\n");
    let out = a.commit_all("Первые заметки").unwrap();
    assert_eq!(out.summary, "Committed 2 files");
    assert!(out.changed);
    assert!(a.status().unwrap().is_clean());

    let again = a.commit_all("Nothing").unwrap();
    assert_eq!(again.summary, "Nothing to commit");
    assert!(!again.changed);

    write(&a, "c.md", "c\n");
    assert_eq!(a.commit_all("   ").unwrap().summary, "Committed 1 file");
    let log = a.last_commits(5).unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].subject, "Update notes: c.md", "empty message uses the default");
    assert_eq!(log[1].subject, "Первые заметки");
    assert_eq!(log[0].author, "Washi Test");
    assert_eq!(log[0].hash.len(), 40);
    assert!(log[0].hash.starts_with(&log[0].short_hash));
    assert!(log[0].time > 1_600_000_000);
    assert!(log[0].relative_date.contains("ago") || log[0].relative_date.contains("now"));
}

#[test]
fn push_without_upstream_sets_it() {
    let world = World::new();
    let a = world.clone("a");
    write(&a, "a.md", "a\n");
    a.commit_all("one").unwrap();

    let out = a.push().unwrap();
    assert_eq!(out.summary, "Pushed 1 commit");
    assert!(out.changed);
    let st = a.status().unwrap();
    assert_eq!(st.upstream.as_deref(), Some("origin/main"));
    assert_eq!((st.ahead, st.behind), (0, 0));
    assert_eq!(world.origin_commits(), 1);

    let again = a.push().unwrap();
    assert_eq!(again.summary, "Already up to date");
    assert!(!again.changed);
}

#[test]
fn fetch_and_pull_bring_remote_commits() {
    let world = World::new();
    let a = world.clone("a");
    write(&a, "base.md", "base\n");
    a.sync("base").unwrap();

    let b = world.clone("b");
    write(&b, "from b 1.md", "1\n");
    b.commit_all("b1").unwrap();
    write(&b, "from b 2.md", "2\n");
    b.commit_all("b2").unwrap();
    b.push().unwrap();

    write(&a, "local.md", "local\n");
    a.commit_all("local").unwrap();
    assert_eq!(a.status().unwrap().behind, 0, "not fetched yet");

    let fetched = a.fetch().unwrap();
    assert_eq!(fetched.summary, "2 new commits to pull");
    assert!(fetched.changed);
    let st = a.status().unwrap();
    assert_eq!((st.ahead, st.behind), (1, 2));

    let pulled = a.pull().unwrap();
    assert_eq!(pulled.summary, "Pulled 2 commits");
    assert!(pulled.changed);
    let st = a.status().unwrap();
    assert_eq!((st.ahead, st.behind), (1, 0));
    assert_eq!(read(&a, "from b 2.md"), "2\n");

    assert_eq!(a.pull().unwrap().summary, "Already up to date");
}

#[test]
fn pull_autostashes_uncommitted_changes() {
    let world = World::new();
    let a = world.clone("a");
    write(&a, "note.md", "one\n");
    a.sync("").unwrap();
    let b = world.clone("b");
    write(&b, "other.md", "b\n");
    b.sync("").unwrap();

    write(&a, "note.md", "edited, not committed\n");
    assert_eq!(a.pull().unwrap().summary, "Pulled 1 commit");
    assert_eq!(read(&a, "note.md"), "edited, not committed\n");
    assert_eq!(a.status().unwrap().state_of(&a.root().join("note.md")), Some(FileState::Modified));
}

/// a and b both change the same line of note.md; b pushes first.
fn conflicting_world() -> (World, Repo) {
    let world = World::new();
    let a = world.clone("a");
    write(&a, "note.md", "line\n");
    a.sync("base").unwrap();
    let b = world.clone("b");
    write(&b, "note.md", "theirs\n");
    b.sync("theirs").unwrap();
    write(&a, "note.md", "mine\n");
    a.commit_all("mine").unwrap();
    (world, a)
}

#[test]
fn rebase_conflict_then_abort() {
    let (_world, a) = conflicting_world();
    let note = a.root().join("note.md");

    match a.pull() {
        Err(Error::Conflict { files }) => assert_eq!(files, vec![note.clone()]),
        other => panic!("expected a conflict, got {other:?}"),
    }
    let st = a.status().unwrap();
    assert_eq!(st.operation, Some(Operation::Rebase));
    assert_eq!(a.operation(), Some(Operation::Rebase));
    assert_eq!(st.branch, None, "HEAD is detached during a rebase");
    assert_eq!(st.conflicts(), vec![note.clone()]);
    assert_eq!(st.state_of(&note), Some(FileState::Conflicted));

    assert_eq!(a.commit_all("x"), Err(Error::InProgress(Operation::Rebase)));
    assert_eq!(a.sync("x"), Err(Error::InProgress(Operation::Rebase)));
    assert!(matches!(a.merge_abort(), Err(Error::Failed(_))));
    assert!(
        matches!(a.rebase_continue(), Err(Error::Conflict { files }) if files == vec![note.clone()]),
        "markers still in the file"
    );

    let out = a.rebase_abort().unwrap();
    assert_eq!(out.summary, "Rebase aborted");
    let st = a.status().unwrap();
    assert_eq!(st.operation, None);
    assert_eq!(st.branch.as_deref(), Some("main"));
    assert_eq!((st.ahead, st.behind), (1, 1));
    assert_eq!(read(&a, "note.md"), "mine\n");
}

#[test]
fn rebase_conflict_then_continue_and_sync() {
    let (world, a) = conflicting_world();
    assert!(matches!(a.sync(""), Err(Error::Conflict { .. })));
    assert_eq!(a.operation(), Some(Operation::Rebase));

    write(&a, "note.md", "mine and theirs\n");
    let out = a.rebase_continue().unwrap();
    assert_eq!(out.summary, "Rebase completed");
    assert_eq!(a.operation(), None);

    let synced = a.sync("").unwrap();
    assert_eq!(synced.summary, "Pushed 1 commit");
    assert_eq!(world.origin_commits(), 3);
    assert_eq!(
        sh(&world.origin(), &["show", "main:note.md"]),
        "mine and theirs"
    );
}

#[test]
fn sync_end_to_end() {
    let world = World::new();
    let a = world.clone("a");
    write(&a, "a1.md", "a1\n");
    let out = a.sync("from a").unwrap();
    assert_eq!(out.summary, "Committed 1 file, pushed 1 commit");
    assert!(out.changed);

    let b = world.clone("b");
    assert_eq!(read(&b, "a1.md"), "a1\n");
    write(&b, "b1.md", "b1\n");
    assert_eq!(b.sync("from b").unwrap().summary, "Committed 1 file, pushed 1 commit");

    write(&a, "a2.md", "a2\n");
    assert_eq!(
        a.sync("").unwrap().summary,
        "Committed 1 file, pulled 1 commit, pushed 1 commit"
    );
    assert_eq!(read(&a, "b1.md"), "b1\n");

    assert_eq!(b.sync("").unwrap().summary, "Pulled 1 commit");
    assert_eq!(read(&b, "a2.md"), "a2\n");

    let idle = a.sync("").unwrap();
    assert_eq!(idle.summary, "Already up to date");
    assert!(!idle.changed);
    assert_eq!(world.origin_commits(), 3);
    assert_eq!(a.last_commits(10).unwrap()[0].subject, "Update notes: a2.md");
}

#[test]
fn sync_without_remote_only_commits() {
    let tmp = tempfile::tempdir().unwrap();
    sh(tmp.path(), &["init", "-q", "solo"]);
    let repo = Repo::discover(&tmp.path().join("solo")).unwrap();
    assert!(!repo.status().unwrap().has_remote);
    write(&repo, "x.md", "x\n");
    assert_eq!(repo.sync("").unwrap().summary, "Committed 1 file (no remote to sync with)");
    assert_eq!(repo.sync("").unwrap().summary, "Nothing to commit (no remote to sync with)");
    assert!(matches!(repo.push(), Err(Error::Failed(_))));
    assert!(matches!(repo.pull(), Err(Error::Failed(_))));
}

#[test]
fn discover_from_nested_folder_and_file() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(Repo::discover(tmp.path()), None, "not a repository");
    sh(tmp.path(), &["init", "-q", "notes"]);
    let root = tmp.path().join("notes");
    let deep = root.join("journal/2026/ноябрь");
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("day one.md"), "hi\n").unwrap();

    let from_dir = Repo::discover(&deep).unwrap();
    assert_eq!(from_dir.root(), root);
    let from_file = Repo::discover(&deep.join("day one.md")).unwrap();
    assert_eq!(from_file.root(), root);
    let st = from_file.status().unwrap();
    assert_eq!(st.state_of(&deep.join("day one.md")), Some(FileState::Untracked));
    assert!(st.dir_has_changes(&root.join("journal")));

    // Through the canonical (symlink-resolved) spelling as well.
    let canonical = fs::canonicalize(&deep).unwrap();
    let repo = Repo::discover(&canonical).unwrap();
    assert_eq!(repo.root(), fs::canonicalize(&root).unwrap());

    assert_eq!(Repo::discover(&root.join(".git")), None, "inside .git there is no work tree");
}

#[test]
fn unreachable_remote_is_a_network_error() {
    let tmp = tempfile::tempdir().unwrap();
    sh(tmp.path(), &["init", "-q", "r"]);
    let root = tmp.path().join("r");
    sh(&root, &["remote", "add", "origin", "ssh://git@nonexistent.invalid/notes.git"]);
    let repo = Repo::discover(&root).unwrap();
    write(&repo, "a.md", "a\n");
    repo.commit_all("a").unwrap();
    match repo.push() {
        Err(Error::Network(_)) => {}
        other => panic!("expected a network error, got {other:?}"),
    }
    sh(&root, &["remote", "set-url", "origin", "https://nonexistent.invalid/notes.git"]);
    match repo.fetch() {
        Err(Error::Network(_)) => {}
        other => panic!("expected a network error, got {other:?}"),
    }
}

#[test]
fn missing_remote_repository_is_reported() {
    let tmp = tempfile::tempdir().unwrap();
    sh(tmp.path(), &["init", "-q", "r"]);
    let root = tmp.path().join("r");
    sh(&root, &["remote", "add", "origin", "../does-not-exist.git"]);
    let repo = Repo::discover(&root).unwrap();
    write(&repo, "a.md", "a\n");
    let err = repo.sync("").unwrap_err();
    assert_eq!(
        err,
        Error::Failed("The remote repository doesn't exist or isn't a git repository.".into())
    );
    assert_eq!(repo.last_commits(1).unwrap().len(), 1, "the commit stays");
}

#[test]
fn timeouts_kill_the_whole_process_group() {
    let tmp = tempfile::tempdir().unwrap();
    let start = Instant::now();
    let out = run::run_with_limits(
        tmp.path(),
        ["-c", "alias.nap=!sleep 30", "nap"],
        Kind::Local,
        &[],
        Limits { total: Duration::from_millis(300), idle: None },
    )
    .unwrap();
    assert!(out.timed_out && !out.success);
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());

    let start = Instant::now();
    let out = run::run_with_limits(
        tmp.path(),
        ["-c", "alias.nap=!echo working; sleep 30", "nap"],
        Kind::Network,
        &[],
        Limits { total: Duration::from_secs(60), idle: Some(Duration::from_millis(300)) },
    )
    .unwrap();
    assert!(out.timed_out);
    assert_eq!(out.stdout_str().trim(), "working");
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
}

#[test]
fn progress_output_is_collapsed() {
    assert_eq!(
        run::clean("Counting: 10%\rCounting: 100%, done.\r\n\nremote: x\n"),
        "Counting: 100%, done.\nremote: x"
    );
}

#[test]
fn default_commit_messages() {
    let mut st = Status::default();
    assert_eq!(default_commit_message(&st), "Update notes");
    let mut add = |name: &str| {
        st.files.insert(PathBuf::from("/n").join(name), FileState::Modified);
        default_commit_message(&st)
    };
    assert_eq!(add("a.md"), "Update notes: a.md");
    assert_eq!(add("dir/b.md"), "Update notes: a.md and b.md");
    assert_eq!(add("c.md"), "Update notes: a.md, c.md and b.md");
    assert_eq!(add("d.md"), "Update notes: a.md, c.md and 2 more");
    assert_eq!(add("e.md"), "Update notes: a.md, c.md and 3 more");
}
