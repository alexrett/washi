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
