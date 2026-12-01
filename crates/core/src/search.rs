//! Plain-text search: matches in a string, over the notes in a folder, and
//! the fuzzy match Quick Open ranks file names with.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Folders the sidebar and folder search never descend into (besides
/// hidden ones).
pub const SKIP_DIRS: &[&str] = &["node_modules", "target", "__pycache__"];

/// Files bigger than this are not searched.
const MAX_FILE: u64 = 8 << 20;

/// Byte ranges of the non-overlapping matches of `query` in `text`, in order.
/// Without `case_sensitive`, letters match in either case (one character to
/// one character, so the ranges are the text's own).
pub fn find_all(text: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        return text
            .match_indices(query)
            .map(|(start, m)| start..start + m.len())
            .collect();
    }
    let needle: Vec<char> = query.chars().map(fold).collect();
    let hay: Vec<(usize, char)> = text.char_indices().map(|(i, c)| (i, fold(c))).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        if hay[i..i + needle.len()].iter().map(|(_, c)| *c).eq(needle.iter().copied()) {
            let start = hay[i].0;
            let end = hay.get(i + needle.len()).map_or(text.len(), |(at, _)| *at);
            out.push(start..end);
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

fn fold(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// The notes (Markdown and text files) under `root`, depth first, sorted by
/// path; hidden entries and [`SKIP_DIRS`] are left out. Stops at `limit`.
pub fn notes_in(root: &Path, limit: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(root, 0, limit, &mut out);
    out
}

fn walk(dir: &Path, depth: usize, limit: usize, out: &mut Vec<PathBuf>) {
    if depth > 24 || out.len() >= limit {
        return;
    }
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<(PathBuf, bool)> = read
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || SKIP_DIRS.contains(&name.as_ref()) {
                return None;
            }
            let path = e.path();
            let kind = e.file_type().ok()?;
            // Symlinked folders are followed only if they don't loop back.
            let is_dir = kind.is_dir() || (kind.is_symlink() && path.is_dir());
            Some((path, is_dir))
        })
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, is_dir) in entries {
        if out.len() >= limit {
            return;
        }
        if is_dir {
            if std::fs::canonicalize(&path)
                .ok()
                .zip(std::fs::canonicalize(dir).ok())
                .is_some_and(|(target, here)| here.starts_with(&target))
            {
                continue;
            }
            walk(&path, depth + 1, limit, out);
        } else if crate::filekind::is_markdown_path(&path) {
            out.push(path);
        }
    }
}

/// One match in a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// Byte range of the match in the file.
    pub range: Range<usize>,
    /// Line number, from 0.
    pub line: usize,
    /// The line around the match, shortened to fit a row.
    pub snippet: String,
    /// The match within `snippet`.
    pub highlight: Range<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileHits {
    pub path: PathBuf,
    pub hits: Vec<Hit>,
}

/// What [`search_folder`] found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FolderResults {
    pub files: Vec<FileHits>,
    /// Matches in all, including ones past the limit.
    pub total: usize,
    /// More matches exist than `files` lists.
    pub truncated: bool,
}

/// Search every note under `root`. `open` holds the text of notes open
/// with unsaved edits, searched instead of their files. Gives up early
/// (returning what it has) when `cancel` is set; lists at most `max_hits`
/// matches.
pub fn search_folder(
    root: &Path,
    query: &str,
    case_sensitive: bool,
    max_hits: usize,
    open: &std::collections::HashMap<PathBuf, String>,
    cancel: &AtomicBool,
) -> FolderResults {
    let mut results = FolderResults::default();
    if query.is_empty() {
        return results;
    }
    let mut listed = 0;
    for path in notes_in(root, 50_000) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let text = match open.get(&path) {
            Some(text) => text.clone(),
            None => {
                if std::fs::metadata(&path).map_or(true, |m| m.len() > MAX_FILE) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else { continue };
                text
            }
        };
        let ranges = find_all(&text, query, case_sensitive);
        if ranges.is_empty() {
            continue;
        }
        results.total += ranges.len();
        if listed >= max_hits {
            results.truncated = true;
            continue;
        }
        let take = ranges.len().min(max_hits - listed);
        results.truncated |= take < ranges.len();
        listed += take;
        results.files.push(FileHits {
            path,
            hits: hits(&text, &ranges[..take]),
        });
    }
    results
}

fn hits(text: &str, ranges: &[Range<usize>]) -> Vec<Hit> {
    let mut line = 0;
    let mut line_start = 0;
    let mut scanned = 0;
    ranges
        .iter()
        .map(|range| {
            for (i, b) in text[scanned..range.start].bytes().enumerate() {
                if b == b'\n' {
                    line += 1;
                    line_start = scanned + i + 1;
                }
            }
            scanned = range.start;
            let line_end = text[range.start..].find('\n').map_or(text.len(), |i| range.start + i);
            let (snippet, highlight) = snippet(&text[line_start..line_end], range.start - line_start..range.end.min(line_end) - line_start);
            Hit {
                range: range.clone(),
                line,
                snippet,
                highlight,
            }
        })
        .collect()
}

/// The line with the match, trimmed: at most ~30 characters before it and
/// ~100 after.
fn snippet(line: &str, at: Range<usize>) -> (String, Range<usize>) {
    const BEFORE: usize = 30;
    const AFTER: usize = 100;
    let head = &line[..at.start];
    let lead = head.trim_start();
    let mut start = at.start - lead.len();
    let mut prefix = "";
    if lead.chars().count() > BEFORE {
        let skip = lead.chars().count() - BEFORE;
        start += lead.char_indices().nth(skip).map_or(0, |(i, _)| i);
        prefix = "…";
    }
    let tail = &line[at.end..];
    let (tail, suffix) = match tail.char_indices().nth(AFTER) {
        Some((i, _)) => (&tail[..i], "…"),
        None => (tail.trim_end(), ""),
    };
    let snippet = format!("{prefix}{}{}{tail}{suffix}", &line[start..at.start], &line[at.clone()]);
    let from = prefix.len() + at.start - start;
    (snippet, from..from + at.len())
}

/// Fuzzy match for Quick Open: every query character appears in `candidate`
/// in order (case-insensitive). Higher is better; matches at the start of a
/// word, consecutive runs and short candidates score higher. Returns the
/// matched characters' byte offsets too.
pub fn fuzzy(candidate: &str, query: &str) -> Option<(i64, Vec<usize>)> {
    let query: Vec<char> = query.chars().filter(|c| !c.is_whitespace()).map(fold).collect();
    if query.is_empty() {
        return Some((0, Vec::new()));
    }
    let chars: Vec<(usize, char)> = candidate.char_indices().collect();
    let mut positions = Vec::with_capacity(query.len());
    let mut score: i64 = 0;
    let mut qi = 0;
    let mut previous: Option<usize> = None;
    for (ci, (at, c)) in chars.iter().enumerate() {
        if qi == query.len() {
            break;
        }
        if fold(*c) != query[qi] {
            continue;
        }
        let boundary = ci == 0
            || chars[ci - 1].1.is_ascii_punctuation()
            || chars[ci - 1].1.is_whitespace()
            || (c.is_uppercase() && chars[ci - 1].1.is_lowercase());
        score += 1;
        if boundary {
            score += 8;
        }
        if previous.is_some_and(|p| p + 1 == ci) {
            score += 5;
        }
        previous = Some(ci);
        positions.push(*at);
        qi += 1;
    }
    (qi == query.len()).then(|| (score * 100 - chars.len() as i64, positions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_ignoring_case() {
        assert_eq!(find_all("Мир мир МИР", "мир", false), vec![0..6, 7..13, 14..20]);
        assert_eq!(find_all("Мир мир МИР", "мир", true), vec![7..13]);
        assert_eq!(find_all("aaaa", "aa", false), vec![0..2, 2..4]);
        assert!(find_all("abc", "", false).is_empty());
        assert_eq!(find_all("ẞ ß", "ß", false), vec![0..3, 4..6]);
    }

    #[test]
    fn hits_carry_lines_and_snippets() {
        let text = "first line\n  second has needle here\nneedle";
        let ranges = find_all(text, "needle", false);
        let hits = hits(text, &ranges);
        assert_eq!(hits[0].line, 1);
        assert_eq!(hits[0].snippet, "second has needle here");
        assert_eq!(&hits[0].snippet[hits[0].highlight.clone()], "needle");
        assert_eq!(hits[1].line, 2);
        let long = format!("{}needle", "слово ".repeat(20));
        let (s, h) = snippet(&long, long.len() - 6..long.len());
        assert!(s.starts_with('…'));
        assert_eq!(&s[h], "needle");
    }

    #[test]
    fn folder_search() {
        let dir = std::env::temp_dir().join(format!("washi-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join("a.md"), "Alpha\nbeta alpha").unwrap();
        std::fs::write(dir.join("sub/b.markdown"), "nothing").unwrap();
        std::fs::write(dir.join("sub/c.md"), "ALPHA").unwrap();
        std::fs::write(dir.join(".git/d.md"), "alpha").unwrap();
        std::fs::write(dir.join("e.rs"), "alpha").unwrap();
        let cancel = AtomicBool::new(false);
        let none = std::collections::HashMap::new();
        let found = search_folder(&dir, "alpha", false, 100, &none, &cancel);
        assert_eq!(found.total, 3);
        assert_eq!(found.files.len(), 2);
        assert_eq!(found.files[0].hits.len(), 2);
        let capped = search_folder(&dir, "alpha", false, 1, &none, &cancel);
        let open = std::collections::HashMap::from([(dir.join("sub/b.markdown"), "now alpha".to_string())]);
        assert_eq!(search_folder(&dir, "alpha", false, 100, &open, &cancel).total, 4, "unsaved text counts");
        assert!(capped.truncated);
        assert_eq!(capped.files.len(), 1);
        assert_eq!(notes_in(&dir, 10).len(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fuzzy_ranks_word_starts() {
        assert!(fuzzy("readme.md", "rdm").is_some());
        assert!(fuzzy("readme.md", "xyz").is_none());
        let (word, _) = fuzzy("notes/project-plan.md", "pp").unwrap();
        let (inner, _) = fuzzy("notes/happy.md", "pp").unwrap();
        assert!(word > inner);
        let (_, at) = fuzzy("Заметка", "зам").unwrap();
        assert_eq!(at, vec![0, 2, 4]);
    }
}
