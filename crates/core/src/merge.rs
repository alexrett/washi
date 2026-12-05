//! Three-way merge of a note, line by line: the edits made here (`ours`)
//! and the edits that arrived in the file from elsewhere (`theirs`, another
//! device through iCloud), both made to `base`.
//!
//! Edits to different lines both apply. Where both sides changed the same
//! lines differently, ours wins: the person is typing them right now. Text
//! both sides added at the same place is all kept: theirs first, then ours.

use similar::{Algorithm, DiffOp, capture_diff_slices};

/// One side's change: base lines `start..end` become `lines`.
struct Hunk<'a> {
    start: usize,
    end: usize,
    lines: &'a [&'a str],
}

fn hunks<'a>(base: &[&str], other: &'a [&'a str]) -> Vec<Hunk<'a>> {
    capture_diff_slices(Algorithm::Myers, base, other)
        .into_iter()
        .filter_map(|op| match op {
            DiffOp::Equal { .. } => None,
            DiffOp::Delete { old_index, old_len, .. } => Some(Hunk {
                start: old_index,
                end: old_index + old_len,
                lines: &[],
            }),
            DiffOp::Insert { old_index, new_index, new_len } => Some(Hunk {
                start: old_index,
                end: old_index,
                lines: &other[new_index..new_index + new_len],
            }),
            DiffOp::Replace { old_index, old_len, new_index, new_len } => Some(Hunk {
                start: old_index,
                end: old_index + old_len,
                lines: &other[new_index..new_index + new_len],
            }),
        })
        .collect()
}

/// `base[start..end]` with `hunks` (all inside that range) applied.
fn apply(base: &[&str], start: usize, end: usize, hunks: &[&Hunk]) -> String {
    let mut out = String::new();
    let mut at = start;
    for hunk in hunks {
        out.extend(base[at..hunk.start].iter().copied());
        out.extend(hunk.lines.iter().copied());
        at = hunk.end;
    }
    out.extend(base[at..end].iter().copied());
    out
}

/// Merge `ours` and `theirs`, both edited from `base`.
pub fn merge3(base: &str, ours: &str, theirs: &str) -> String {
    if ours == base || ours == theirs {
        return theirs.to_string();
    }
    if theirs == base {
        return ours.to_string();
    }
    let base_lines: Vec<&str> = base.split_inclusive('\n').collect();
    let our_lines: Vec<&str> = ours.split_inclusive('\n').collect();
    let their_lines: Vec<&str> = theirs.split_inclusive('\n').collect();
    let ours = hunks(&base_lines, &our_lines);
    let theirs = hunks(&base_lines, &their_lines);

    let mut out = String::new();
    let mut at = 0;
    let (mut i, mut j) = (0, 0);
    while i < ours.len() || j < theirs.len() {
        // A cluster: the next hunk and every hunk of either side touching it.
        let first = match (ours.get(i), theirs.get(j)) {
            (Some(a), Some(b)) => a.start.min(b.start),
            (Some(a), None) => a.start,
            (None, Some(b)) => b.start,
            (None, None) => break,
        };
        let (mut start, mut end) = (first, first);
        let (mut mine, mut yours) = (Vec::new(), Vec::new());
        loop {
            let overlaps = |h: &Hunk| h.start < end || h.start == start;
            if let Some(h) = ours.get(i).filter(|h| overlaps(h)) {
                start = start.min(h.start);
                end = end.max(h.end);
                mine.push(h);
                i += 1;
            } else if let Some(h) = theirs.get(j).filter(|h| overlaps(h)) {
                start = start.min(h.start);
                end = end.max(h.end);
                yours.push(h);
                j += 1;
            } else {
                break;
            }
        }
        out.extend(base_lines[at..start].iter().copied());
        let our_text = apply(&base_lines, start, end, &mine);
        let their_text = apply(&base_lines, start, end, &yours);
        if yours.is_empty() || our_text == their_text {
            out.push_str(&our_text);
        } else if mine.is_empty() {
            out.push_str(&their_text);
        } else if start == end {
            // Both added text at the same place: keep both.
            out.push_str(&their_text);
            if !their_text.is_empty() && !their_text.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&our_text);
        } else {
            out.push_str(&our_text);
        }
        at = end;
    }
    out.extend(base_lines[at..].iter().copied());
    out
}

#[cfg(test)]
mod tests {
    use super::merge3;

    #[test]
    fn edits_to_different_lines_both_apply() {
        let base = "one\ntwo\nthree\n";
        let ours = "one!\ntwo\nthree\n";
        let theirs = "one\ntwo\nthree?\n";
        assert_eq!(merge3(base, ours, theirs), "one!\ntwo\nthree?\n");
    }

    #[test]
    fn one_side_unchanged_takes_the_other() {
        assert_eq!(merge3("a\n", "a\n", "b\n"), "b\n");
        assert_eq!(merge3("a\n", "b\n", "a\n"), "b\n");
    }

    #[test]
    fn the_same_line_changed_on_both_keeps_ours() {
        assert_eq!(merge3("a\nb\n", "a\nmine\n", "a\ntheirs\n"), "a\nmine\n");
    }

    #[test]
    fn the_same_edit_on_both_applies_once() {
        assert_eq!(merge3("a\nb\n", "a\nc\n", "a\nc\n"), "a\nc\n");
    }

    #[test]
    fn text_added_at_the_same_place_keeps_both() {
        let base = "title\n";
        assert_eq!(merge3(base, "title\nmine\n", "title\ntheirs\n"), "title\ntheirs\nmine\n");
    }

    #[test]
    fn an_edit_next_to_an_insertion_merges() {
        let base = "a\nb\nc\n";
        let ours = "a\nb\nnew\nc\n";
        let theirs = "A\nb\nc\n";
        assert_eq!(merge3(base, ours, theirs), "A\nb\nnew\nc\n");
    }

    #[test]
    fn a_last_line_without_a_newline() {
        let base = "a\nb";
        assert_eq!(merge3(base, "a!\nb", "a\nb?"), "a!\nb?");
    }
}
