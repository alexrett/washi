//! Open-and-save check over real files, without writing anything:
//! `cargo run -p editor --example roundtrip_check -- <file or dir>...`
//! For each `.md` it reports whether a save with no edits would be
//! byte-identical, and the first differing line when it is not. With
//! `--edit` it instead types a word at the end of the first paragraph and
//! reports files where the merge fell back to rewriting everything.

use std::path::{Path, PathBuf};
use std::time::Instant;

use markdown_editor::{BlockEditorModel, BlockKind, BlockPosition, BlockSelection, EditOrigin, canonicalize};
use note_core::blocks::top_level_blocks;
use note_core::preserve::{Outcome, merge, merge_with_outcome};

fn trunc(s: &str) -> String {
    s.chars().take(120).collect()
}

/// Type a word at the end of the first paragraph; `None` if there is none.
fn edited_source(original: &str) -> Option<String> {
    let mut model = BlockEditorModel::from_markdown(original, markdown_editor::extensions()).ok()?;
    let (block, offset) = model
        .document()
        .leaves()
        .find(|l| l.kind() == BlockKind::Paragraph && l.text().is_some_and(|t| !t.is_empty()))
        .map(|l| (l.id(), l.text().unwrap_or_default().len()))?;
    model.set_selection(BlockSelection::caret(BlockPosition::new(block, offset))).ok()?;
    model.insert_text(" правка", EditOrigin::Typing).ok()?;
    Some(model.source())
}

fn edit_mode(files: &[PathBuf]) {
    let (mut merged, mut canonical, mut none) = (0, 0, 0);
    for path in files {
        let Ok(original) = std::fs::read_to_string(path) else { continue };
        let Some(edited) = edited_source(&original) else {
            none += 1;
            continue;
        };
        let (saved, outcome) = merge_with_outcome(&original, &edited, &canonicalize);
        match outcome {
            Outcome::Merged => {
                merged += 1;
                // Every top-level block but the edited one must be
                // byte-identical, and so must the text between blocks.
                let (ob, sb) = (top_level_blocks(&original), top_level_blocks(&saved));
                let changed: Vec<usize> = (0..ob.len().max(sb.len()))
                    .filter(|&i| match (ob.get(i), sb.get(i)) {
                        (Some(a), Some(b)) => original[a.clone()] != saved[b.clone()],
                        _ => true,
                    })
                    .collect();
                if changed.len() != 1 {
                    println!("SPILL {} (blocks {changed:?})", path.display());
                    for &i in changed.iter().take(3) {
                        let was = ob.get(i).map(|r| &original[r.clone()]).unwrap_or("<none>");
                        let now = sb.get(i).map(|r| &saved[r.clone()]).unwrap_or("<none>");
                        println!("  was: {:?}\n  now: {:?}", trunc(was), trunc(now));
                    }
                }
            }
            Outcome::Canonical => {
                canonical += 1;
                println!("CANONICAL {}", path.display());
                let attempt = note_core::preserve::merge_attempt(&original, &edited, &canonicalize);
                let back = canonicalize(&attempt);
                let (ab, eb) = (top_level_blocks(&back), top_level_blocks(&edited));
                println!("  blocks: merged reads back as {}, editor has {}", ab.len(), eb.len());
                if let Some(i) = (0..ab.len().min(eb.len())).find(|&i| back[ab[i].clone()] != edited[eb[i].clone()]) {
                    let (x, y) = (&back[ab[i].clone()], &edited[eb[i].clone()]);
                    let at = x.char_indices().zip(y.chars()).find(|((_, a), b)| a != b).map_or(x.len().min(y.len()), |((i, _), _)| i);
                    let from = x[..at].char_indices().rev().nth(60).map_or(0, |(i, _)| i);
                    let end = |s: &str| s.char_indices().map(|(i, _)| i).find(|&i| i >= at + 80).unwrap_or(s.len());
                    println!("  back:   {:?}", &x[from..end(x)]);
                    println!("  editor: {:?}", &y[from..end(y)]);
                    let cy = canonicalize(&edited);
                    println!("  editor text is canonical-stable: {}", cy.trim_end() == edited.trim_end());
                }
            }
            Outcome::Unchanged => println!("UNCHANGED?! {}", path.display()),
        }
    }
    println!("\nedit mode: {merged} merged, {canonical} fell back to canonical, {none} without a paragraph");
}

fn collect(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            let hidden = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
            if !hidden && p.file_name().is_none_or(|n| n != "node_modules") {
                collect(&p, out);
            }
        }
    } else if path.extension().is_some_and(|e| e == "md" || e == "markdown") {
        out.push(path.to_path_buf());
    }
}

fn main() {
    let mut files = Vec::new();
    let mut edit = false;
    for arg in std::env::args().skip(1) {
        if arg == "--edit" {
            edit = true;
        } else {
            collect(Path::new(&arg), &mut files);
        }
    }
    files.sort();
    if edit {
        edit_mode(&files);
        return;
    }
    let (mut same, mut diff, mut skipped) = (0, 0, 0);
    let mut slowest = (0u128, PathBuf::new());
    for path in &files {
        let Ok(original) = std::fs::read_to_string(path) else {
            skipped += 1;
            continue;
        };
        let start = Instant::now();
        let saved = merge(&original, &canonicalize(&original), &canonicalize);
        let ms = start.elapsed().as_millis();
        if ms > slowest.0 {
            slowest = (ms, path.clone());
        }
        if saved == original {
            same += 1;
        } else {
            diff += 1;
            let line = original
                .lines()
                .zip(saved.lines())
                .position(|(a, b)| a != b)
                .unwrap_or_else(|| original.lines().count().min(saved.lines().count()));
            println!("DIFF {} (line {})", path.display(), line + 1);
            println!("  was: {:?}", original.lines().nth(line).unwrap_or("<end>"));
            println!("  now: {:?}", saved.lines().nth(line).unwrap_or("<end>"));
        }
    }
    println!(
        "\n{} files: {same} identical, {diff} changed, {skipped} unreadable; slowest {} ms ({})",
        files.len(),
        slowest.0,
        slowest.1.display()
    );
}
