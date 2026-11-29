//! Working-tree status and its `git status --porcelain=v2 -z` parser.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// How a file differs from the last commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FileState {
    /// Tracked and changed (content or type).
    Modified,
    /// New and staged (a new file not yet added is [`FileState::Untracked`]).
    Added,
    /// Tracked and removed from disk or from the index.
    Deleted,
    /// Staged as a rename (or copy) target. Renames done on disk show up as
    /// `Deleted` + `Untracked` until they are staged.
    Renamed,
    /// Not tracked by git (and not ignored).
    Untracked,
    /// Has unresolved merge conflicts.
    Conflicted,
}

/// A multi-step operation git is in the middle of, usually stopped by a
/// conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    Rebase,
    Merge,
    CherryPick,
    Revert,
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Operation::Rebase => "rebase",
            Operation::Merge => "merge",
            Operation::CherryPick => "cherry-pick",
            Operation::Revert => "revert",
        })
    }
}

/// A snapshot of the repository's state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// Current branch; `None` when HEAD is detached (also during a rebase).
    pub branch: Option<String>,
    /// Upstream branch such as `origin/main`. `None` when none is configured
    /// or it doesn't exist on the remote (yet), e.g. right after cloning an
    /// empty repository; if [`Status::has_remote`] is true,
    /// [`crate::Repo::push`] then publishes the branch.
    pub upstream: Option<String>,
    /// Commits on the branch that the upstream doesn't have (0 without an upstream).
    pub ahead: u32,
    /// Commits on the upstream that the branch doesn't have, as of the last fetch.
    pub behind: u32,
    /// Changed files, keyed by absolute path (under [`crate::Repo::root`]).
    pub files: BTreeMap<PathBuf, FileState>,
    /// An operation in progress (rebase, merge, ...).
    pub operation: Option<Operation>,
    /// Whether the repository has at least one remote.
    pub has_remote: bool,
}

impl Status {
    /// The state of one file, `None` when it is unchanged (or unknown).
    pub fn state_of(&self, path: &Path) -> Option<FileState> {
        self.files.get(path).copied()
    }

    /// Whether any file inside `dir` (at any depth) has changes.
    pub fn dir_has_changes(&self, dir: &Path) -> bool {
        self.files
            .range(dir.to_path_buf()..)
            .take_while(|(path, _)| path.starts_with(dir))
            .any(|(path, _)| path != dir)
    }

    /// No changed files. (There may still be commits to push: see [`Status::ahead`].)
    pub fn is_clean(&self) -> bool {
        self.files.is_empty()
    }

    /// Files with unresolved conflicts.
    pub fn conflicts(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter(|(_, state)| **state == FileState::Conflicted)
            .map(|(path, _)| path.clone())
            .collect()
    }
}

/// Parses `git status --porcelain=v2 --branch -z` output. Paths are joined
/// onto `root`. `operation` and `has_remote` are left for the caller.
pub(crate) fn parse_porcelain_v2(out: &[u8], root: &Path) -> Status {
    let mut status = Status::default();
    let mut upstream = None;
    let mut entries = out.split(|&b| b == 0);
    while let Some(entry) = entries.next() {
        let Some(&kind) = entry.first() else { continue };
        match kind {
            b'#' => parse_header(entry, &mut status, &mut upstream),
            b'1' => {
                // 1 XY sub mH mI mW hH hI path
                let fields: Vec<&[u8]> = entry.splitn(9, |&b| b == b' ').collect();
                if let [_, xy, .., path] = fields[..]
                    && fields.len() == 9
                {
                    status.files.insert(root.join(bytes_to_path(path)), ordinary_state(xy));
                }
            }
            b'2' => {
                // 2 XY sub mH mI mW hH hI Xscore path NUL origPath
                let fields: Vec<&[u8]> = entry.splitn(10, |&b| b == b' ').collect();
                let _orig = entries.next();
                if let [_, xy, .., path] = fields[..]
                    && fields.len() == 10
                {
                    let state = match xy {
                        [_, b'D'] => FileState::Deleted,
                        [b'C', _] => FileState::Added,
                        _ => FileState::Renamed,
                    };
                    status.files.insert(root.join(bytes_to_path(path)), state);
                }
            }
            b'u' => {
                // u XY sub m1 m2 m3 mW h1 h2 h3 path
                let fields: Vec<&[u8]> = entry.splitn(11, |&b| b == b' ').collect();
                if fields.len() == 11 {
                    status.files.insert(root.join(bytes_to_path(fields[10])), FileState::Conflicted);
                }
            }
            b'?' => {
                if let Some(path) = entry.get(2..).filter(|p| !p.is_empty()) {
                    status.files.insert(root.join(bytes_to_path(path)), FileState::Untracked);
                }
            }
            _ => {} // '!' ignored files, or something newer git invents.
        }
    }
    status
}

fn ordinary_state(xy: &[u8]) -> FileState {
    match xy {
        [b'D', _] | [_, b'D'] => FileState::Deleted,
        [b'A', _] => FileState::Added,
        _ => FileState::Modified,
    }
}

/// `branch.ab` only appears when the upstream commit exists, so the
/// upstream is only reported once both headers were seen.
fn parse_header(entry: &[u8], status: &mut Status, upstream: &mut Option<String>) {
    let line = String::from_utf8_lossy(entry);
    let Some(rest) = line.strip_prefix("# ") else { return };
    let (key, value) = rest.split_once(' ').unwrap_or((rest, ""));
    match key {
        "branch.head" if value != "(detached)" => status.branch = Some(value.to_string()),
        "branch.upstream" => *upstream = Some(value.to_string()),
        "branch.ab" => {
            status.upstream = upstream.clone();
            for part in value.split(' ') {
                if let Some(n) = part.strip_prefix('+') {
                    status.ahead = n.parse().unwrap_or(0);
                } else if let Some(n) = part.strip_prefix('-') {
                    status.behind = n.parse().unwrap_or(0);
                }
            }
        }
        _ => {}
    }
}

#[cfg(unix)]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/notes";

    fn p(rel: &str) -> PathBuf {
        Path::new(ROOT).join(rel)
    }

    #[test]
    fn parses_branch_headers() {
        let out = b"# branch.oid 1234abcd\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +3 -2\0";
        let s = parse_porcelain_v2(out, Path::new(ROOT));
        assert_eq!(s.branch.as_deref(), Some("main"));
        assert_eq!(s.upstream.as_deref(), Some("origin/main"));
        assert_eq!((s.ahead, s.behind), (3, 2));
        assert!(s.is_clean());
    }

    #[test]
    fn parses_detached_and_initial() {
        let out = b"# branch.oid (initial)\0# branch.head (detached)\0";
        let s = parse_porcelain_v2(out, Path::new(ROOT));
        assert_eq!(s.branch, None);
        assert_eq!(s.upstream, None);
        let gone = b"# branch.oid (initial)\0# branch.head main\0# branch.upstream origin/main\0";
        assert_eq!(parse_porcelain_v2(gone, Path::new(ROOT)).upstream, None, "upstream not on the remote");
        assert_eq!((s.ahead, s.behind), (0, 0));
    }

    #[test]
    fn parses_every_entry_kind() {
        let h = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
        let out = format!(
            "# branch.oid {h}\0# branch.head feature/x\0\
             1 .M N... 100644 100644 100644 {h} {h} modified.md\0\
             1 M. N... 100644 100644 100644 {h} {h} dir/staged mod.md\0\
             1 A. N... 000000 100644 100644 {h} {h} new file.md\0\
             1 .D N... 100644 100644 000000 {h} {h} gone.md\0\
             1 D. N... 100644 000000 000000 {h} {h} removed.md\0\
             1 AM N... 000000 100644 100644 {h} {h} added then edited.md\0\
             2 R. N... 100644 100644 100644 {h} {h} R100 renamed to.md\0old name.md\0\
             2 C. N... 100644 100644 100644 {h} {h} C75 copy.md\0orig.md\0\
             u UU N... 100644 100644 100644 100644 {h} {h} {h} conflict here.md\0\
             ? заметки/черновик ёж.md\0\
             ? with  two  spaces .md\0\
             ! ignored.md\0"
        );
        let s = parse_porcelain_v2(out.as_bytes(), Path::new(ROOT));
        assert_eq!(s.branch.as_deref(), Some("feature/x"));
        assert_eq!(s.state_of(&p("modified.md")), Some(FileState::Modified));
        assert_eq!(s.state_of(&p("dir/staged mod.md")), Some(FileState::Modified));
        assert_eq!(s.state_of(&p("new file.md")), Some(FileState::Added));
        assert_eq!(s.state_of(&p("gone.md")), Some(FileState::Deleted));
        assert_eq!(s.state_of(&p("removed.md")), Some(FileState::Deleted));
        assert_eq!(s.state_of(&p("added then edited.md")), Some(FileState::Added));
        assert_eq!(s.state_of(&p("renamed to.md")), Some(FileState::Renamed));
        assert_eq!(s.state_of(&p("old name.md")), None, "origPath is not an entry");
        assert_eq!(s.state_of(&p("copy.md")), Some(FileState::Added));
        assert_eq!(s.state_of(&p("orig.md")), None);
        assert_eq!(s.state_of(&p("conflict here.md")), Some(FileState::Conflicted));
        assert_eq!(s.state_of(&p("заметки/черновик ёж.md")), Some(FileState::Untracked));
        assert_eq!(s.state_of(&p("with  two  spaces .md")), Some(FileState::Untracked));
        assert_eq!(s.state_of(&p("ignored.md")), None);
        assert_eq!(s.files.len(), 11);
        assert_eq!(s.conflicts(), vec![p("conflict here.md")]);
    }

    #[test]
    fn dir_has_changes_is_component_wise() {
        let mut s = Status::default();
        s.files.insert(p("a/b/c.md"), FileState::Modified);
        s.files.insert(p("a-b.md"), FileState::Untracked);
        assert!(s.dir_has_changes(Path::new(ROOT)));
        assert!(s.dir_has_changes(&p("a")));
        assert!(s.dir_has_changes(&p("a/b")));
        assert!(!s.dir_has_changes(&p("a/b/c.md")), "a file is not its own child");
        assert!(!s.dir_has_changes(&p("a/bb")));
        assert!(!s.dir_has_changes(&p("a-")));
        assert!(!s.dir_has_changes(&p("z")));
    }

    #[test]
    fn tolerates_garbage() {
        let s = parse_porcelain_v2(b"1 short\0\0? \0# \0#\0", Path::new(ROOT));
        assert_eq!(s.branch, None);
        assert!(s.files.is_empty());
    }
}
