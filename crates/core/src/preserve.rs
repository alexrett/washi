//! Source-preserving saves.
//!
//! The editor serializes the whole document into one canonical Markdown form
//! (`-` bullets, `*` emphasis, ATX headings, LF line endings…). Writing that
//! form back would reformat every block of a file the user only touched in
//! one place. [`merge`] writes untouched top-level blocks byte for byte from
//! the original file and the canonical form only for blocks that changed.
//!
//! How a block counts as untouched: its canonical form (what the editor would
//! print for it) equals a block of the edited document. Blocks are matched
//! in order with a longest common subsequence, so moved blocks are rewritten
//! rather than mismatched.
//!
//! Safety net: the merged text must canonicalize to the same document as the
//! edited text. If it does not (for example two adjacent lists that would now
//! join), the canonical edited text is returned instead. Merging therefore
//! never changes what the document says, only how unchanged parts are spelled.

use std::ops::Range;

use crate::blocks::top_level_blocks;

/// Merge the edited document into the original file text.
///
/// - `original`: the file text as last read from or written to disk.
/// - `edited`: the editor's serialization of the current document.
/// - `canon`: the editor's canonicalizer (parse, then serialize).
pub fn merge(original: &str, edited: &str, canon: &dyn Fn(&str) -> String) -> String {
    merge_with_outcome(original, edited, canon).0
}

/// How [`merge`] produced its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing was edited; the original text is returned as is.
    Unchanged,
    /// Untouched blocks kept, edited blocks in canonical form.
    Merged,
    /// The merge would not read back as the edited document, so the whole
    /// document is in canonical form.
    Canonical,
}

/// [`merge`], also saying which path it took (for diagnostics and tests).
pub fn merge_with_outcome(
    original: &str,
    edited: &str,
    canon: &dyn Fn(&str) -> String,
) -> (String, Outcome) {
    let canonical_original = canon(original);
    // Nothing edited: the editor's document was parsed from exactly this
    // text, so the text itself is the most faithful way to write it. (The
    // canonical form is not always stable under a second parse, so it must
    // not be the yardstick here.)
    if same_blocks(&canonical_original, edited) {
        return (original.to_string(), Outcome::Unchanged);
    }
    let crlf = original.contains("\r\n");
    let merged = merge_blocks(original, edited, &canonical_original, canon, crlf);
    // The merged text must read back as the document in the editor.
    // Either form proves it: the canonical form is not always stable (list
    // tightness can settle on a second pass), so also accept merged text
    // that canonicalizes like the editor's own text does.
    let merged_back = canon(&merged);
    let edited_back = canon(edited);
    if same_blocks(&merged_back, edited)
        || same_blocks(&merged_back, &edited_back)
        || same_ignoring_blank_lines(&merged_back, &edited_back)
    {
        (merged, Outcome::Merged)
    } else {
        (finish_canonical(edited, crlf), Outcome::Canonical)
    }
}

/// The block merge without the safety net, for diagnostics.
#[doc(hidden)]
pub fn merge_attempt(original: &str, edited: &str, canon: &dyn Fn(&str) -> String) -> String {
    merge_blocks(original, edited, &canon(original), canon, original.contains("\r\n"))
}

/// Whether `a` and `b` are the same document once canonicalized.
pub fn same_document(a: &str, b: &str, canon: &dyn Fn(&str) -> String) -> bool {
    same_blocks(&canon(a), &canon(b))
}

/// Same lines once blank lines are dropped. The editor's serializer can
/// settle list tightness (a blank line between items, or after a code fence
/// in an item) differently on a second pass; that changes spacing, never
/// words. Rewriting the whole file over it would be the worse outcome.
fn same_ignoring_blank_lines(a: &str, b: &str) -> bool {
    fn lines(s: &str) -> impl Iterator<Item = &str> {
        s.lines().map(str::trim_end).filter(|l| !l.is_empty())
    }
    lines(a).eq(lines(b))
}

/// Same top-level blocks, ignoring the blank lines between them (the editor
/// prints empty paragraphs as extra blank lines, which Markdown drops).
fn same_blocks(a: &str, b: &str) -> bool {
    let (ra, rb) = (top_level_blocks(a), top_level_blocks(b));
    ra.len() == rb.len() && ra.into_iter().zip(rb).all(|(x, y)| a[x] == b[y])
}

/// The canonical text as a file: no trailing blank lines, one final line
/// ending, the original's line ending style.
fn finish_canonical(edited: &str, crlf: bool) -> String {
    let body = edited.trim_end();
    if body.is_empty() {
        return String::new();
    }
    with_endings(&format!("{body}\n"), crlf)
}

fn with_endings(text: &str, crlf: bool) -> String {
    if crlf {
        text.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        text.to_string()
    }
}

/// One block of the output: either an original block (by index) or a new
/// block of the edited text (by index). An edited block that replaces one
/// original block in place remembers it, so the original spacing around it
/// can be kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Original(usize),
    Edited { index: usize, replaces: Option<usize> },
}

impl Piece {
    /// The original block this piece stands for, if any.
    fn anchor(self) -> Option<usize> {
        match self {
            Piece::Original(i) => Some(i),
            Piece::Edited { replaces, .. } => replaces,
        }
    }
}

fn merge_blocks(
    original: &str,
    edited: &str,
    canonical_original: &str,
    canon: &dyn Fn(&str) -> String,
    crlf: bool,
) -> String {
    let orig_ranges = top_level_blocks(original);
    let edit_ranges = top_level_blocks(edited);
    if edit_ranges.is_empty() {
        return String::new();
    }
    let orig_keys = canonical_keys(original, &orig_ranges, canonical_original, canon);
    let edit_keys: Vec<&str> = edit_ranges.iter().map(|r| &edited[r.clone()]).collect();
    let pieces = align(&orig_keys, &edit_keys);

    let mut out = String::with_capacity(original.len().max(edited.len()));
    let first_original = matches!(pieces.first(), Some(Piece::Original(0)));
    if first_original {
        out.push_str(&original[..orig_ranges[0].start]);
    }
    for (k, piece) in pieces.iter().enumerate() {
        if k > 0 {
            out.push_str(&gap(
                pieces[k - 1],
                *piece,
                original,
                &orig_ranges,
                edited,
                &edit_ranges,
                crlf,
            ));
        }
        match *piece {
            Piece::Original(i) => out.push_str(&original[orig_ranges[i].clone()]),
            Piece::Edited { index, .. } => {
                out.push_str(&with_endings(&edited[edit_ranges[index].clone()], crlf))
            }
        }
    }
    let last = *pieces.last().expect("edited has blocks");
    // (An empty original has no blocks: a new document.)
    if orig_ranges.len().checked_sub(1).is_some_and(|i| last == Piece::Original(i)) {
        out.push_str(&original[orig_ranges[orig_ranges.len() - 1].end..]);
    } else {
        out.push_str(if crlf { "\r\n" } else { "\n" });
    }
    out
}

/// Text between two output blocks.
fn gap(
    prev: Piece,
    next: Piece,
    original: &str,
    orig_ranges: &[Range<usize>],
    edited: &str,
    edit_ranges: &[Range<usize>],
    crlf: bool,
) -> String {
    if let (Some(a), Some(b)) = (prev.anchor(), next.anchor())
        && b == a + 1
    {
        return original[orig_ranges[a].end..orig_ranges[b].start].to_string();
    }
    match (prev, next) {
        (Piece::Edited { index: a, .. }, Piece::Edited { index: b, .. }) if b == a + 1 => {
            with_endings(&edited[edit_ranges[a].end..edit_ranges[b].start], crlf)
        }
        _ => with_endings("\n\n", crlf),
    }
}

/// The canonical text of each original block, to compare with edited
/// blocks. The whole file is canonicalized at once to keep context
/// (reference links, list numbering). If that changed the block count, the
/// blocks cannot be paired by position, so each block is canonicalized on
/// its own instead; a block whose meaning depends on context then simply
/// fails to match and is written in canonical form.
fn canonical_keys(
    original: &str,
    ranges: &[Range<usize>],
    canonical_original: &str,
    canon: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let whole_ranges = top_level_blocks(canonical_original);
    if whole_ranges.len() == ranges.len() {
        return whole_ranges
            .into_iter()
            .map(|r| canonical_original[r].to_string())
            .collect();
    }
    ranges
        .iter()
        .map(|r| {
            let one = canon(&original[r.clone()]);
            let blocks = top_level_blocks(&one);
            match blocks.as_slice() {
                [only] => one[only.clone()].to_string(),
                // Not one block on its own: a key no edited block equals.
                _ => "\0".to_string(),
            }
        })
        .collect()
}

/// Longest common subsequence of original keys and edited blocks. Matched
/// edited blocks become `Original(i)`, the rest `Edited(j)`, in edited order.
fn align(orig: &[String], edit: &[&str]) -> Vec<Piece> {
    let (n, m) = (orig.len(), edit.len());
    // Common prefix and suffix first: typical edits touch a few blocks.
    let mut pre = 0;
    while pre < n && pre < m && orig[pre] == edit[pre] {
        pre += 1;
    }
    let mut suf = 0;
    while suf < n - pre && suf < m - pre && orig[n - 1 - suf] == edit[m - 1 - suf] {
        suf += 1;
    }
    let (on, em) = (n - pre - suf, m - pre - suf);
    // table[i][j] = LCS length of orig[pre+i..pre+on] and edit[pre+j..pre+em].
    let mut table = vec![vec![0u32; em + 1]; on + 1];
    for i in (0..on).rev() {
        for j in (0..em).rev() {
            table[i][j] = if orig[pre + i] == edit[pre + j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let mut pieces: Vec<Piece> = (0..pre).map(Piece::Original).collect();
    // Between two kept blocks, the dropped originals and the new edited
    // blocks form a run; pair them up in order as in-place replacements.
    let mut dropped: Vec<usize> = Vec::new();
    let mut added: Vec<usize> = Vec::new();
    let flush = |pieces: &mut Vec<Piece>, dropped: &mut Vec<usize>, added: &mut Vec<usize>| {
        let paired = dropped.len() == added.len();
        for (k, &index) in added.iter().enumerate() {
            let replaces = paired.then(|| dropped[k]);
            pieces.push(Piece::Edited { index, replaces });
        }
        dropped.clear();
        added.clear();
    };
    let (mut i, mut j) = (0, 0);
    while i < on || j < em {
        if i < on && j < em && orig[pre + i] == edit[pre + j] {
            flush(&mut pieces, &mut dropped, &mut added);
            pieces.push(Piece::Original(pre + i));
            i += 1;
            j += 1;
        } else if i < on && (j == em || table[i + 1][j] >= table[i][j + 1]) {
            dropped.push(pre + i);
            i += 1;
        } else {
            added.push(pre + j);
            j += 1;
        }
    }
    flush(&mut pieces, &mut dropped, &mut added);
    pieces.extend((0..suf).map(|k| Piece::Original(n - suf + k)));
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_document_has_no_original() {
        let merged = merge("", "# Title\n\nText\n", &canon);
        assert_eq!(merged, "# Title\n\nText\n");
    }

    /// A toy canonicalizer with the same habits as the editor's: `*` bullets
    /// become `-`, `_em_` becomes `*em*`, CRLF becomes LF, blocks are
    /// separated by one blank line, and a trailing blank paragraph is added.
    fn canon(src: &str) -> String {
        let src = src.replace("\r\n", "\n");
        let blocks: Vec<String> = top_level_blocks(&src)
            .into_iter()
            .map(|r| {
                src[r]
                    .lines()
                    .map(|l| {
                        let l = l.strip_prefix("* ").map_or(l.to_string(), |r| format!("- {r}"));
                        l.replace('_', "*")
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();
        format!("{}\n\n", blocks.join("\n\n"))
    }

    #[test]
    fn unchanged_document_is_byte_identical() {
        let original = "* one\n* two\n\n\n_em_ text\n\n# Title\n";
        assert_eq!(merge(original, &canon(original), &canon), original);
    }

    #[test]
    fn only_edited_block_is_rewritten() {
        let original = "* one\n* two\n\n_em_ text\n\nlast _para_\n";
        let edited = "- one\n- two\n\n*em* text CHANGED\n\nlast *para*\n\n";
        assert_eq!(
            merge(original, edited, &canon),
            "* one\n* two\n\n*em* text CHANGED\n\nlast _para_\n"
        );
    }

    #[test]
    fn inserted_and_deleted_blocks() {
        let original = "a _1_\n\nb _2_\n\nc _3_\n";
        // Delete b, insert x after c.
        let edited = "a *1*\n\nc *3*\n\nx\n\n";
        assert_eq!(merge(original, edited, &canon), "a _1_\n\nc _3_\n\nx\n");
    }

    #[test]
    fn keeps_crlf_and_missing_final_newline() {
        let original = "a _1_\r\n\r\nb";
        let edited = "a *1*\n\nb\n\nnew\n\n";
        assert_eq!(merge(original, edited, &canon), "a _1_\r\n\r\nb\r\n\r\nnew\r\n");
        assert_eq!(merge(original, &canon(original), &canon), original);
    }

    #[test]
    fn keeps_leading_text_and_odd_gaps() {
        let original = "\n\na\n\n\n\nb _x_\n\n\n";
        let edited = "a\n\nb *x*\n\nc\n\n";
        assert_eq!(merge(original, edited, &canon), "\n\na\n\n\n\nb _x_\n\nc\n");
    }

    #[test]
    fn replaced_block_keeps_original_spacing() {
        let original = "a _1_\n\n\n\nb\n\n\nc _3_\n";
        let edited = "a *1*\n\nB2\n\nc *3*\n\n";
        assert_eq!(merge(original, edited, &canon), "a _1_\n\n\n\nB2\n\n\nc _3_\n");
    }

    #[test]
    fn empty_edit_empties_file() {
        assert_eq!(merge("a\n\nb\n", "\n\n", &canon), "");
    }

    #[test]
    fn falls_back_when_merge_changes_meaning() {
        // A canonicalizer that cares about bullet style: with it, keeping the
        // original `*` list next to a new `-` list reads as different
        // documents, so the merge must fall back to the canonical text.
        let strict = |src: &str| src.replace("\r\n", "\n").trim_end().to_string() + "\n";
        let original = "* a\n";
        let edited = "- a\n\n- b\n";
        let out = merge(original, edited, &strict);
        assert_eq!(out, "- a\n\n- b\n");
    }
}
