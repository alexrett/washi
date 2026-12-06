//! Bringing fetched commits into the local branch: fast-forward, or a
//! three-way merge whose conflicts are settled by keeping both versions.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use git2::build::CheckoutBuilder;
use git2::{Commit, Index, IndexEntry, Oid, Repository, Signature};

use crate::Error;

/// Stage bits of [`IndexEntry::flags`] (`GIT_INDEX_ENTRY_STAGEMASK`).
const STAGE_MASK: u16 = 0x3000;
/// Mode of a submodule entry; there's no file to copy for those.
const GITLINK: u32 = 0o160000;

/// What [`integrate`] did.
pub(crate) struct Merged {
    /// Commits that arrived (0 when already up to date or only ahead).
    pub(crate) pulled: usize,
    /// Files whose two versions were kept (repo-relative), each with the
    /// copy holding the other side's version, when one was made.
    pub(crate) conflicts: Vec<(PathBuf, Option<PathBuf>)>,
}

/// Brings `theirs` (the fetched `remote_branch`) into `refs/heads/<branch>`,
/// whose commit is `ours` (`None` before the first commit), updating the
/// working tree. The working tree must be clean (everything committed).
pub(crate) fn integrate(
    repo: &Repository,
    branch: &str,
    remote_branch: &str,
    ours: Option<Oid>,
    theirs: Oid,
    sig: &Signature<'_>,
    remote_name: &str,
) -> Result<Merged, Error> {
    let Some(ours) = ours else {
        let pulled = count_commits(repo, theirs, None)?;
        move_branch(repo, branch, None, theirs, "sync: pull")?;
        return Ok(Merged { pulled, conflicts: Vec::new() });
    };
    if ours == theirs || repo.graph_descendant_of(ours, theirs)? {
        return Ok(Merged { pulled: 0, conflicts: Vec::new() });
    }
    let pulled = count_commits(repo, theirs, Some(ours))?;
    if repo.graph_descendant_of(theirs, ours)? {
        move_branch(repo, branch, Some(ours), theirs, "sync: fast-forward")?;
        return Ok(Merged { pulled, conflicts: Vec::new() });
    }

    let our_commit = repo.find_commit(ours)?;
    let their_commit = repo.find_commit(theirs)?;
    let mut index = repo.merge_commits(&our_commit, &their_commit, None)?;
    let conflicts = if index.has_conflicts() {
        keep_both(repo, &mut index, &their_commit)?
    } else {
        Vec::new()
    };
    let tree = repo.find_tree(index.write_tree_to(repo)?)?;
    let mut message = format!("Merge {remote_name}/{remote_branch}");
    match conflicts.as_slice() {
        [] => {}
        [(one, _)] => message.push_str(&format!("\n\nKept both versions of {}.", one.display())),
        many => message.push_str(&format!("\n\nKept both versions of {} files.", many.len())),
    }
    let merge = repo.commit(None, sig, sig, &message, &tree, &[&our_commit, &their_commit])?;
    move_branch(repo, branch, Some(ours), merge, "sync: merge")?;
    Ok(Merged { pulled, conflicts })
}

/// Checks out `to` (from `from`, the current HEAD commit) without touching
/// files changed meanwhile, then points the branch at it.
fn move_branch(repo: &Repository, branch: &str, from: Option<Oid>, to: Oid, log: &str) -> Result<(), Error> {
    let target = repo.find_commit(to)?;
    let mut checkout = CheckoutBuilder::new();
    checkout.safe();
    if let Err(e) = repo.checkout_tree(target.as_object(), Some(&mut checkout)) {
        return Err(if e.code() == git2::ErrorCode::Conflict {
            Error::other("Some files changed while syncing. Sync again.")
        } else {
            e.into()
        });
    }
    let name = format!("refs/heads/{branch}");
    match from {
        Some(from) => repo.reference_matching(&name, to, true, from, log)?,
        None => repo.reference(&name, to, false, log)?,
    };
    Ok(())
}

/// Commits reachable from `tip` but not from `hide`.
pub(crate) fn count_commits(repo: &Repository, tip: Oid, hide: Option<Oid>) -> Result<usize, Error> {
    let mut walk = repo.revwalk()?;
    walk.push(tip)?;
    if let Some(hide) = hide {
        walk.hide(hide)?;
    }
    Ok(walk.count())
}

/// Resolves every conflict in the merged `index` without losing anything:
///
/// - both sides changed a file: ours stays at its path, theirs is added
///   next to it as `<stem> (conflict <their short hash>).<ext>`;
/// - one side deleted a file the other changed: the changed version stays.
///
/// Returns the conflicted paths (repo-relative), each with its copy.
fn keep_both(
    repo: &Repository,
    index: &mut Index,
    theirs: &Commit<'_>,
) -> Result<Vec<(PathBuf, Option<PathBuf>)>, Error> {
    let tag = theirs.as_object().short_id()?.as_str().unwrap_or("theirs").to_string();
    let conflicts = index.conflicts()?.collect::<Result<Vec<_>, _>>()?;
    let mut taken: HashSet<Vec<u8>> = index.iter().map(|e| e.path).collect();
    let workdir = repo.workdir().map(Path::to_path_buf);
    let mut paths = Vec::new();
    for conflict in conflicts {
        let Some(path) = [&conflict.our, &conflict.their, &conflict.ancestor]
            .into_iter()
            .flatten()
            .map(|e| e.path.clone())
            .next()
        else {
            continue;
        };
        index.conflict_remove(&bytes_to_path(&path))?;
        let mut copy = None;
        match (conflict.our, conflict.their) {
            (Some(our), Some(mut their)) => {
                taken.insert(our.path.clone());
                index.add(&stage0(our))?;
                if their.mode != GITLINK {
                    their.path = copy_name(&their.path, &tag, |candidate| {
                        taken.contains(candidate)
                            || workdir.as_ref().is_some_and(|w| w.join(bytes_to_path(candidate)).exists())
                    });
                    taken.insert(their.path.clone());
                    copy = Some(bytes_to_path(&their.path));
                    index.add(&stage0(their))?;
                }
            }
            (Some(kept), None) | (None, Some(kept)) => {
                taken.insert(kept.path.clone());
                index.add(&stage0(kept))?;
            }
            (None, None) => {}
        }
        paths.push((bytes_to_path(&path), copy));
    }
    if index.has_conflicts() {
        return Err(Error::other("Couldn't settle the merge conflicts."));
    }
    Ok(paths)
}

fn stage0(mut entry: IndexEntry) -> IndexEntry {
    entry.flags &= !STAGE_MASK;
    entry
}

/// `dir/name.ext` → `dir/name (conflict <tag>).ext`, or `… <tag> 2).ext` and
/// so on while `taken` says the name is in use.
pub(crate) fn copy_name(path: &[u8], tag: &str, taken: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let (dir, name) = match path.iter().rposition(|&b| b == b'/') {
        Some(i) => path.split_at(i + 1),
        None => (&path[..0], path),
    };
    // A leading dot starts a hidden name, not an extension.
    let (stem, ext) = match name.iter().rposition(|&b| b == b'.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, &name[name.len()..]),
    };
    let mut n = 1;
    loop {
        let suffix = if n == 1 { format!(" (conflict {tag})") } else { format!(" (conflict {tag} {n})") };
        let candidate = [dir, stem, suffix.as_bytes(), ext].concat();
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(unix)]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
pub(crate) fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).replace('/', std::path::MAIN_SEPARATOR_STR))
}
