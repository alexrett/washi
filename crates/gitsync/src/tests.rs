//! End-to-end tests against bare repositories in temp folders (local
//! transport; no network).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;

use git2::Repository;
use tempfile::TempDir;

use crate::*;

thread_local! {
    static BEFORE_PUSH: RefCell<Option<Box<dyn FnMut()>>> = RefCell::new(None);
}

/// Called by `net::push_branch` right before pushing (test hook).
pub(crate) fn before_push() {
    let hook = BEFORE_PUSH.with(|h| h.borrow_mut().take());
    if let Some(mut hook) = hook {
        hook();
    }
}

fn hermetic() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        // Keep the developer's ~/.gitconfig (default branch, excludes file…)
        // out of the tests.
        for level in [git2::ConfigLevel::Global, git2::ConfigLevel::XDG, git2::ConfigLevel::System] {
            git2::opts::set_search_path(level, "").unwrap();
        }
    });
}

fn creds() -> Credentials {
    Credentials::default()
}

fn author(name: &str) -> Author {
    Author { name: name.into(), email: format!("{}@example.com", name.to_lowercase()) }
}

/// A temp folder holding a bare `remote.git` whose HEAD is `main`.
struct World {
    tmp: TempDir,
}

impl World {
    fn new() -> World {
        hermetic();
        let tmp = tempfile::tempdir().unwrap();
        let bare = Repository::init_bare(tmp.path().join("remote.git")).unwrap();
        bare.set_head("refs/heads/main").unwrap();
        World { tmp }
    }

    fn url(&self) -> String {
        self.remote_path().to_str().unwrap().to_string()
    }

    fn remote_path(&self) -> PathBuf {
        self.tmp.path().join("remote.git")
    }

    fn remote_head(&self) -> Option<git2::Oid> {
        let bare = Repository::open_bare(self.remote_path()).unwrap();
        bare.refname_to_id("refs/heads/main").ok()
    }

    fn clone(&self, name: &str) -> PathBuf {
        let dir = self.tmp.path().join(name);
        clone(&self.url(), None, &dir, &creds(), |_| {}).unwrap();
        dir
    }

    /// A remote with `files`, pushed from a scratch clone.
    fn seeded(files: &[(&str, &str)]) -> World {
        let world = World::new();
        let seed = world.clone("seed");
        for (path, text) in files {
            write(&seed, path, text);
        }
        sync(&seed, &creds(), &author("Seed")).unwrap();
        world
    }
}

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn sync_ok(dir: &Path) -> Outcome {
    sync(dir, &creds(), &author("Tester")).unwrap()
}

fn assert_clean(dir: &Path) {
    let status = status(dir).unwrap();
    assert!(status.is_clean(), "unexpected changes: {status:?}");
    let repo = Repository::open(dir).unwrap();
    assert_eq!(repo.state(), git2::RepositoryState::Clean);
}

#[test]
fn clone_from_bare_repo() {
    let world = World::seeded(&[("a.md", "# A\n"), ("sub/b.md", "B\n")]);
    let mut events = Vec::new();
    let dir = world.tmp.path().join("phone");
    clone(&world.url(), None, &dir, &creds(), |p| events.push(p)).unwrap();
    assert_eq!(read(&dir, "a.md"), "# A\n");
    assert_eq!(read(&dir, "sub/b.md"), "B\n");
    assert!(is_repo(&dir));
    assert_eq!(current_branch(&dir).as_deref(), Some("main"));
    assert_eq!(remote_url(&dir), Some(world.url()));
    assert!(events.iter().any(|p| matches!(p, Progress::CheckingOut { .. })));
    assert_clean(&dir);
    // The branch tracks origin/main, like a CLI clone.
    let repo = Repository::open(&dir).unwrap();
    let branch = repo.find_branch("main", git2::BranchType::Local).unwrap();
    assert_eq!(branch.upstream().unwrap().name().unwrap(), Some("origin/main"));
}

#[test]
fn clone_specific_branch_and_errors() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let tmp = world.tmp.path();

    let err = clone(&world.url(), Some("nope"), &tmp.join("x"), &creds(), |_| {}).unwrap_err();
    assert!(matches!(err, Error::Other(_)), "{err:?}");
    assert!(!tmp.join("x").exists(), "a failed clone leaves nothing behind");

    let missing = tmp.join("missing.git");
    let err = clone(missing.to_str().unwrap(), None, &tmp.join("y"), &creds(), |_| {}).unwrap_err();
    assert_eq!(err, Error::NotFound);

    fs::create_dir(tmp.join("full")).unwrap();
    write(&tmp.join("full"), "keep.md", "mine");
    let err = clone(&world.url(), None, &tmp.join("full"), &creds(), |_| {}).unwrap_err();
    assert!(matches!(err, Error::Other(_)));
    assert_eq!(read(&tmp.join("full"), "keep.md"), "mine");

    // An existing empty folder is fine, and so is a file:// URL.
    fs::create_dir(tmp.join("empty")).unwrap();
    let url = format!("file://{}", world.url());
    clone(&url, Some("main"), &tmp.join("empty"), &creds(), |_| {}).unwrap();
    assert_eq!(read(&tmp.join("empty"), "a.md"), "A\n");

    assert_eq!(status(tmp).unwrap_err(), Error::NotARepo);
    assert!(!is_repo(tmp));
}

#[test]
fn sync_pushes_local_edits_and_another_clone_pulls_them() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    write(&phone, "a.md", "A edited\n");
    write(&phone, "new.md", "New\n");
    let status = status(&phone).unwrap();
    assert_eq!((status.modified, status.new, status.deleted), (1, 1, 0));
    assert_eq!(status.files, vec![PathBuf::from("a.md"), PathBuf::from("new.md")]);

    let out = sync_ok(&phone);
    assert_eq!((out.committed, out.pulled, out.pushed), (2, 0, 1));
    assert_eq!(out.summary, "Committed 2 files, pushed 1 commit");
    assert!(out.conflicts.is_empty());
    assert_clean(&phone);
    let repo = Repository::open(&phone).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(head.message().ok(), Some("Update notes: a.md and new.md"));
    assert_eq!(head.author().name().ok(), Some("Tester"));
    assert_eq!(world.remote_head(), Some(head.id()));

    let out = sync_ok(&laptop);
    assert_eq!((out.committed, out.pulled, out.pushed), (0, 1, 0));
    assert_eq!(out.summary, "Pulled 1 commit");
    assert_eq!(read(&laptop, "a.md"), "A edited\n");
    assert_eq!(read(&laptop, "new.md"), "New\n");
    assert_clean(&laptop);
}

#[test]
fn no_change_sync_is_a_no_op() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    let before = world.remote_head();
    let out = sync_ok(&phone);
    assert_eq!(out, Outcome { summary: "Already up to date".into(), ..Outcome::default() });
    assert_eq!(world.remote_head(), before);
    let repo = Repository::open(&phone).unwrap();
    assert_eq!(repo.head().unwrap().target(), before);
}

#[test]
fn divergent_edits_to_different_files_merge() {
    let world = World::seeded(&[("a.md", "A\n"), ("b.md", "B\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    write(&laptop, "b.md", "B from laptop\n");
    sync_ok(&laptop);
    write(&phone, "a.md", "A from phone\n");
    let out = sync_ok(&phone);
    assert_eq!((out.committed, out.pulled, out.pushed), (1, 1, 2), "{out:?}");
    assert!(out.conflicts.is_empty());
    assert_eq!(read(&phone, "a.md"), "A from phone\n");
    assert_eq!(read(&phone, "b.md"), "B from laptop\n");
    assert_clean(&phone);

    let repo = Repository::open(&phone).unwrap();
    let merge = repo.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(merge.parent_count(), 2);
    assert_eq!(merge.summary().unwrap(), Some("Merge origin/main"));

    sync_ok(&laptop);
    assert_eq!(read(&laptop, "a.md"), "A from phone\n");
}

#[test]
fn same_line_edits_keep_both_versions() {
    let world = World::seeded(&[("notes/todo.md", "one\ntwo\nthree\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    write(&laptop, "notes/todo.md", "one\nTWO (laptop)\nthree\n");
    sync_ok(&laptop);
    write(&phone, "notes/todo.md", "one\nTWO (phone)\nthree\n");
    let out = sync_ok(&phone);
    assert_eq!(out.conflicts, vec![phone.join("notes/todo.md")]);
    assert_eq!(out.summary, "Committed 1 file, pulled 1 commit, kept both versions of 1 file, pushed 2 commits");
    assert_eq!(read(&phone, "notes/todo.md"), "one\nTWO (phone)\nthree\n");

    let copies: Vec<String> = fs::read_dir(phone.join("notes"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("todo (conflict "))
        .collect();
    assert_eq!(copies.len(), 1, "{copies:?}");
    let copy = &copies[0];
    assert!(copy.ends_with(").md"), "{copy}");
    assert_eq!(read(&phone.join("notes"), copy), "one\nTWO (laptop)\nthree\n");
    assert_clean(&phone);
    assert_eq!(world.remote_head(), Repository::open(&phone).unwrap().head().unwrap().target());

    // The other side gets both versions too, without conflicts.
    let out = sync_ok(&laptop);
    assert!(out.conflicts.is_empty());
    assert_eq!(read(&laptop, "notes/todo.md"), "one\nTWO (phone)\nthree\n");
    assert_eq!(read(&laptop.join("notes"), copy), "one\nTWO (laptop)\nthree\n");
}

#[test]
fn delete_versus_edit_keeps_the_edit() {
    let world = World::seeded(&[("a.md", "A\n"), ("b.md", "B\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    fs::remove_file(laptop.join("a.md")).unwrap();
    sync_ok(&laptop);
    write(&phone, "a.md", "A edited on phone\n");
    let out = sync_ok(&phone);
    assert_eq!(out.conflicts, vec![phone.join("a.md")]);
    assert_eq!(read(&phone, "a.md"), "A edited on phone\n");
    assert_clean(&phone);
}

#[test]
fn deletions_propagate() {
    let world = World::seeded(&[("a.md", "A\n"), ("dir/b.md", "B\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    fs::remove_file(phone.join("a.md")).unwrap();
    fs::remove_dir_all(phone.join("dir")).unwrap();
    assert_eq!(status(&phone).unwrap().deleted, 2);
    let out = sync_ok(&phone);
    assert_eq!((out.committed, out.pushed), (2, 1));

    let out = sync_ok(&laptop);
    assert_eq!(out.pulled, 1);
    assert!(!laptop.join("a.md").exists());
    assert!(!laptop.join("dir/b.md").exists());
    assert_clean(&laptop);
}

#[test]
fn empty_remote_first_push() {
    let world = World::new();
    let phone = world.clone("phone");
    assert_eq!(current_branch(&phone).as_deref(), Some("main"));
    assert!(status(&phone).unwrap().is_clean());

    // Nothing at all yet: nothing to do.
    assert_eq!(sync_ok(&phone).summary, "Already up to date");

    write(&phone, "first.md", "Hello\n");
    let out = sync_ok(&phone);
    assert_eq!((out.committed, out.pulled, out.pushed), (1, 0, 1));
    assert_eq!(world.remote_head(), Repository::open(&phone).unwrap().head().unwrap().target());

    let laptop = world.clone("laptop");
    assert_eq!(read(&laptop, "first.md"), "Hello\n");
}

#[test]
fn fresh_repository_without_commits_pulls_the_remote() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let dir = world.tmp.path().join("fresh");
    let repo = Repository::init(&dir).unwrap();
    repo.set_head("refs/heads/main").unwrap();
    repo.remote("origin", &world.url()).unwrap();
    write(&dir, ".gitignore", "*.tmp\n");
    write(&dir, "scratch.tmp", "x");

    let out = sync_ok(&dir);
    assert_eq!((out.committed, out.pulled), (1, 1), "{out:?}");
    assert_eq!(read(&dir, "a.md"), "A\n");
    assert_clean(&dir);
    // Unrelated histories were merged and published.
    assert_eq!(out.pushed, 2);
    let laptop = world.clone("laptop");
    assert_eq!(read(&laptop, ".gitignore"), "*.tmp\n");
}

#[test]
fn gitignore_is_respected() {
    let world = World::seeded(&[(".gitignore", "*.tmp\ncache/\n"), ("a.md", "A\n")]);
    let phone = world.clone("phone");
    write(&phone, "x.tmp", "temp");
    write(&phone, "cache/c.md", "cached");
    write(&phone, "b.md", "B\n");

    let status = status(&phone).unwrap();
    assert_eq!(status.files, vec![PathBuf::from("b.md")]);
    let out = sync_ok(&phone);
    assert_eq!(out.committed, 1);

    let laptop = world.clone("laptop");
    assert!(laptop.join("b.md").exists());
    assert!(!laptop.join("x.tmp").exists());
    assert!(!laptop.join("cache").exists());
    assert!(phone.join("x.tmp").exists(), "ignored files stay where they are");
}

#[test]
fn push_race_fetches_merges_and_retries() {
    let world = World::seeded(&[("a.md", "A\n"), ("b.md", "B\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");

    write(&phone, "a.md", "A from phone\n");
    let laptop2 = laptop.clone();
    BEFORE_PUSH.with(|h| {
        *h.borrow_mut() = Some(Box::new(move || {
            // Someone else pushes between our fetch and our push.
            write(&laptop2, "b.md", "B from laptop\n");
            sync(&laptop2, &creds(), &author("Laptop")).unwrap();
        }))
    });
    let out = sync_ok(&phone);
    assert_eq!(out.pulled, 1, "{out:?}");
    assert_eq!(read(&phone, "b.md"), "B from laptop\n");
    assert_eq!(world.remote_head(), Repository::open(&phone).unwrap().head().unwrap().target());
    assert_clean(&phone);
}

#[test]
fn sync_without_remote_only_commits() {
    hermetic();
    let tmp = tempfile::tempdir().unwrap();
    Repository::init(tmp.path()).unwrap();
    write(tmp.path(), "a.md", "A\n");
    let out = sync_ok(tmp.path());
    assert_eq!(out.committed, 1);
    assert_eq!(out.summary, "Committed 1 file (no remote to sync with)");
    assert_eq!(remote_url(tmp.path()), None);
}

#[test]
fn conflict_copy_names() {
    let none = |_: &[u8]| false;
    assert_eq!(merge::copy_name(b"a.md", "abc1234", none), b"a (conflict abc1234).md");
    assert_eq!(merge::copy_name(b"d/e/a.b.md", "abc1234", none), b"d/e/a.b (conflict abc1234).md");
    assert_eq!(merge::copy_name(b"README", "abc1234", none), b"README (conflict abc1234)");
    assert_eq!(merge::copy_name(b".hidden", "abc1234", none), b".hidden (conflict abc1234)");
    let first_taken = |p: &[u8]| p == b"a (conflict abc1234).md";
    assert_eq!(merge::copy_name(b"a.md", "abc1234", first_taken), b"a (conflict abc1234 2).md");
}

#[test]
fn commit_messages() {
    let p = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
    assert_eq!(commit_message(&p(&[])), "Update notes");
    assert_eq!(commit_message(&p(&["x/a.md"])), "Update notes: a.md");
    assert_eq!(commit_message(&p(&["a", "b", "c", "d", "e"])), "Update notes: a, b and 3 more");
}

/// A local HTTP server answering every request with `status` (plus a Basic
/// auth challenge for 401); returns its URL and how many requests it saw.
fn http_server(status: &'static str) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/me/notes.git", listener.local_addr().unwrap());
    let hits = std::sync::Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            counter.fetch_add(1, Ordering::SeqCst);
            let response = format!(
                "HTTP/1.1 {status}\r\nWWW-Authenticate: Basic realm=\"git\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    (url, hits)
}

#[test]
fn rejected_credentials_fail_once_with_auth() {
    hermetic();
    let tmp = tempfile::tempdir().unwrap();
    let (url, hits) = http_server("401 Unauthorized");
    let creds = Credentials { username: "me".into(), token: "wrong".into(), ..Default::default() };
    let err = clone(&url, None, &tmp.path().join("a"), &creds, |_| {}).unwrap_err();
    assert_eq!(err, Error::Auth);
    // One anonymous request and one with the token; no retry loop.
    assert!(hits.load(std::sync::atomic::Ordering::SeqCst) <= 3, "{hits:?}");

    let err = clone(&url, None, &tmp.path().join("b"), &Credentials::default(), |_| {}).unwrap_err();
    assert_eq!(err, Error::Auth);
}

#[test]
fn http_errors_are_classified() {
    hermetic();
    let tmp = tempfile::tempdir().unwrap();
    let (url, _) = http_server("404 Not Found");
    let err = clone(&url, None, &tmp.path().join("a"), &creds(), |_| {}).unwrap_err();
    assert_eq!(err, Error::NotFound);

    // Nothing listens on port 9 (discard) of localhost.
    let err = clone("http://127.0.0.1:9/x.git", None, &tmp.path().join("b"), &creds(), |_| {}).unwrap_err();
    assert!(matches!(err, Error::Network(_)), "{err:?}");
    assert!(err.to_string().starts_with("Couldn't reach the remote"));

    // Over SSH too.
    let err = clone("ssh://git@127.0.0.1:9/x.git", None, &tmp.path().join("c"), &creds(), |_| {}).unwrap_err();
    assert!(matches!(err, Error::Network(_)), "{err:?}");
}

/// Over the network: GitHub's host key passes the pinned check, libssh2
/// reads a generated key, and GitHub turns it down because no account has it.
#[test]
#[ignore = "talks to github.com"]
fn github_ssh_refuses_unknown_key() {
    let tmp = tempfile::tempdir().unwrap();
    let creds = Credentials { ssh: Some(crate::generate_ssh_key("test")), ..Default::default() };
    let err = clone("git@github.com:octocat/Hello-World.git", None, &tmp.path().join("a"), &creds, |_| {}).unwrap_err();
    assert_eq!(err, Error::Auth);
}

#[test]
fn conflict_copies_are_reported() {
    let world = World::seeded(&[("todo.md", "one\ntwo\n")]);
    let phone = world.clone("phone");
    let laptop = world.clone("laptop");
    write(&laptop, "todo.md", "one\nlaptop\n");
    sync_ok(&laptop);
    write(&phone, "todo.md", "one\nphone\n");
    let out = sync_ok(&phone);
    assert_eq!(out.copies.len(), 1, "{out:?}");
    let (file, copy) = &out.copies[0];
    assert_eq!(file, &phone.join("todo.md"));
    assert!(copy.file_name().unwrap().to_str().unwrap().starts_with("todo (conflict "), "{copy:?}");
    assert_eq!(fs::read_to_string(copy).unwrap(), "one\nlaptop\n");
}

#[test]
fn discover_finds_the_top_from_a_subfolder() {
    let world = World::seeded(&[("notes/a.md", "A\n")]);
    let phone = world.clone("phone");
    assert_eq!(discover(&phone.join("notes")), Some(phone.clone()));
    assert_eq!(discover(&phone), Some(phone.clone()));
    assert_eq!(discover(world.tmp.path()), None);
    // Spelled through a link: the top is spelled the same way.
    #[cfg(unix)]
    {
        let link = world.tmp.path().join("link");
        std::os::unix::fs::symlink(&phone, &link).unwrap();
        assert_eq!(discover(&link.join("notes")), Some(link.clone()));
    }
}

#[test]
fn status_lists_changes_and_commits_ahead() {
    let world = World::seeded(&[("a.md", "A\n"), ("b.md", "B\n")]);
    let phone = world.clone("phone");
    write(&phone, "a.md", "A2\n");
    write(&phone, "c.md", "C\n");
    fs::remove_file(phone.join("b.md")).unwrap();
    let st = status(&phone).unwrap();
    assert_eq!(
        st.changes,
        vec![
            (PathBuf::from("a.md"), Change::Modified),
            (PathBuf::from("b.md"), Change::Deleted),
            (PathBuf::from("c.md"), Change::New)
        ]
    );
    assert!(st.has_remote && !st.in_progress && !st.lfs);
    assert_eq!(st.ahead, 0);

    // Committed but not pushed (made with libgit2 directly).
    let repo = Repository::open(&phone).unwrap();
    let mut index = repo.index().unwrap();
    index.add_all(["*"], git2::IndexAddOption::DEFAULT, None).unwrap();
    index.update_all(["*"], None).unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    let sig = git2::Signature::now("T", "t@example.com").unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "local", &tree, &[&head]).unwrap();
    let st = status(&phone).unwrap();
    assert_eq!((st.ahead, st.total()), (1, 0));
    sync_ok(&phone);
    assert_eq!(status(&phone).unwrap().ahead, 0);
}

#[test]
fn configured_upstream_is_used_and_kept() {
    let world = World::seeded(&[("a.md", "A\n")]);
    // A second branch on the remote, tracked by a differently named local one.
    let seed = world.tmp.path().join("seed");
    {
        let repo = Repository::open(&seed).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        repo.branch("drafts", &head, false).unwrap();
        let mut remote = repo.find_remote("origin").unwrap();
        remote.push(&["refs/heads/drafts:refs/heads/drafts"], None).unwrap();
    }
    let phone = world.clone("phone");
    {
        let repo = Repository::open(&phone).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let mut local = repo.branch("mine", &head, false).unwrap();
        repo.set_head("refs/heads/mine").unwrap();
        // Fetch drafts so the upstream ref exists, then track it.
        let mut remote = repo.find_remote("origin").unwrap();
        remote.fetch(&["+refs/heads/drafts:refs/remotes/origin/drafts"], None, None).unwrap();
        local.set_upstream(Some("origin/drafts")).unwrap();
    }
    write(&phone, "d.md", "draft\n");
    let out = sync_ok(&phone);
    assert_eq!((out.committed, out.pushed), (1, 1), "{out:?}");
    let bare = Repository::open_bare(world.remote_path()).unwrap();
    let drafts = bare.refname_to_id("refs/heads/drafts").unwrap();
    assert_eq!(Some(drafts), Repository::open(&phone).unwrap().head().unwrap().target());
    assert!(bare.find_reference("refs/heads/mine").is_err(), "pushed to the upstream, not a new branch");
    let repo = Repository::open(&phone).unwrap();
    let mine = repo.find_branch("mine", git2::BranchType::Local).unwrap();
    assert_eq!(mine.upstream().unwrap().name().unwrap(), Some("origin/drafts"));
    assert_eq!(remote_url(&phone), Some(world.url()));
}

#[test]
fn connect_a_folder_to_an_empty_remote() {
    let world = World::new();
    let dir = world.tmp.path().join("notes");
    write(&dir, "mine.md", "Mine\n");
    connect(&dir, &world.url(), &creds()).unwrap();
    assert!(is_repo(&dir));
    assert_eq!(current_branch(&dir).as_deref(), Some("main"));
    set_autosync(&dir, true).unwrap();
    assert_eq!(autosync(&dir), Some(true));
    let out = sync_ok(&dir);
    assert_eq!((out.committed, out.pushed), (1, 1), "{out:?}");
    let laptop = world.clone("laptop");
    assert_eq!(read(&laptop, "mine.md"), "Mine\n");
    assert_eq!(autosync(&laptop), None);
}

#[test]
fn connect_a_folder_to_a_remote_with_notes() {
    let world = World::seeded(&[("theirs.md", "Theirs\n"), ("same.md", "remote\n")]);
    let dir = world.tmp.path().join("notes");
    write(&dir, "mine.md", "Mine\n");
    write(&dir, "same.md", "local\n");
    connect(&dir, &world.url(), &creds()).unwrap();
    let out = sync_ok(&dir);
    assert_eq!(read(&dir, "theirs.md"), "Theirs\n");
    assert_eq!(read(&dir, "mine.md"), "Mine\n");
    assert_eq!(read(&dir, "same.md"), "local\n");
    assert_eq!(out.copies.len(), 1, "{out:?}");
    assert_eq!(fs::read_to_string(&out.copies[0].1).unwrap(), "remote\n");
    assert_clean(&dir);
    let laptop = world.clone("laptop");
    assert_eq!(read(&laptop, "mine.md"), "Mine\n");
}

#[test]
fn failed_connect_leaves_the_folder_as_it_was() {
    let world = World::new();
    let dir = world.tmp.path().join("notes");
    write(&dir, "mine.md", "Mine\n");
    let missing = world.tmp.path().join("missing.git");
    let err = connect(&dir, missing.to_str().unwrap(), &creds()).unwrap_err();
    assert_eq!(err, Error::NotFound);
    assert!(!dir.join(".git").exists());
    assert_eq!(read(&dir, "mine.md"), "Mine\n");
}

#[test]
fn lfs_repositories_are_not_synced() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    assert!(!uses_lfs(&phone));
    write(&phone, ".gitattributes", "# images\n*.png filter=lfs diff=lfs merge=lfs -text\n");
    assert!(uses_lfs(&phone));
    assert!(status(&phone).unwrap().lfs);
    write(&phone, "a.md", "A\n");
    assert_eq!(sync(&phone, &creds(), &author("T")).unwrap_err(), Error::Lfs);
}

#[test]
fn unfinished_merge_is_reported() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    let repo = Repository::open(&phone).unwrap();
    let head = repo.head().unwrap().target().unwrap();
    fs::write(repo.path().join("MERGE_HEAD"), format!("{head}\n")).unwrap();
    assert!(status(&phone).unwrap().in_progress);
    assert_eq!(sync(&phone, &creds(), &author("T")).unwrap_err(), Error::InProgress);
}

#[test]
fn configured_author_comes_from_git_config() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    assert_eq!(configured_author(&phone), None);
    let repo = Repository::open(&phone).unwrap();
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Ada").unwrap();
    config.set_str("user.email", "ada@example.com").unwrap();
    assert_eq!(configured_author(&phone), Some(Author { name: "Ada".into(), email: "ada@example.com".into() }));
}

#[test]
fn a_written_commit_message_is_used() {
    let world = World::seeded(&[("a.md", "A\n")]);
    let phone = world.clone("phone");
    write(&phone, "a.md", "A2\n");
    sync_with_message(&phone, &creds(), &author("T"), Some("  Plan for May \n")).unwrap();
    let repo = Repository::open(&phone).unwrap();
    assert_eq!(repo.head().unwrap().peel_to_commit().unwrap().message().ok(), Some("Plan for May"));
}

#[test]
fn conflict_copies_are_recognized() {
    let original = |p: &str| conflict_original(Path::new(p));
    assert_eq!(original("dir/note (conflict 1a2b3c4).md"), Some(PathBuf::from("dir/note.md")));
    assert_eq!(original("note (conflict 1a2b3c4 2).md"), Some(PathBuf::from("note.md")));
    assert_eq!(original("todo (conflict abcdef0)"), Some(PathBuf::from("todo")));
    assert_eq!(original("a.tar (conflict abcdef0).gz"), Some(PathBuf::from("a.tar.gz")));
    assert_eq!(original("note.md"), None);
    assert_eq!(original("note (conflict).md"), None);
    assert_eq!(original("note (conflict of ideas).md"), None);
    assert_eq!(original(" (conflict abc).md"), None);
}
