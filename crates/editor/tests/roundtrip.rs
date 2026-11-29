//! Source-preserving saves with the real editor model: a file opened and
//! saved without edits is byte-identical, and an edit rewrites only the
//! edited block. Fixtures live in `tests/fixtures/roundtrip`.

use markdown_editor::{BlockEditorModel, BlockPosition, BlockSelection, EditOrigin, canonicalize};
use note_core::preserve::{merge, same_document};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/roundtrip/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("fixture")
}

fn fixtures() -> Vec<(String, String)> {
    let dir = format!("{}/tests/fixtures/roundtrip", env!("CARGO_MANIFEST_DIR"));
    let mut out: Vec<_> = std::fs::read_dir(dir)
        .expect("fixtures dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name.clone(), fixture(&name))
        })
        .collect();
    out.sort();
    out
}

fn open(source: &str) -> BlockEditorModel {
    BlockEditorModel::from_markdown(source, markdown_editor::extensions()).expect("parse")
}

/// Type `text` at the end of the first leaf whose text contains `needle`.
fn type_after(model: &mut BlockEditorModel, needle: &str, text: &str) {
    let (block, offset) = model
        .document()
        .leaves()
        .find_map(|leaf| {
            let t = leaf.text()?;
            t.contains(needle).then(|| (leaf.id(), t.len()))
        })
        .unwrap_or_else(|| panic!("no leaf contains {needle:?}"));
    model
        .set_selection(BlockSelection::caret(BlockPosition::new(block, offset)))
        .expect("caret");
    model.insert_text(text, EditOrigin::Typing).expect("insert");
}

fn save(original: &str, model: &BlockEditorModel) -> String {
    merge(original, &model.source(), &canonicalize)
}

#[test]
fn unedited_files_save_byte_identical() {
    for (name, original) in fixtures() {
        let model = open(&original);
        assert_eq!(save(&original, &model), original, "fixture {name}");
    }
}

#[test]
fn verbatim_constructs_survive_the_editor() {
    let original = fixture("typora-note.md");
    let canonical = canonicalize(&original);
    for needle in [
        "---\ntitle: Заметка из Typora\ntags: [rust, editor]\n---",
        "$$\n\\int_0^1 x^2\\,dx = \\frac{1}{3}\n$$",
        "$E = mc^2$",
        "[^1]: Текст сноски.",
        "<details>",
    ] {
        assert!(canonical.contains(needle), "lost {needle:?} in:\n{canonical}");
    }
}

#[test]
fn edit_rewrites_only_the_edited_block() {
    let original = fixture("typora-note.md");
    let mut model = open(&original);
    type_after(&mut model, "Скрытый текст.", " Дописано.");
    let saved = save(&original, &model);
    assert!(same_document(&saved, &model.source(), &canonicalize));
    let expected = original.replace("Скрытый текст.", "Скрытый текст. Дописано.");
    assert_eq!(saved, expected);
}

#[test]
fn edit_in_crlf_file_keeps_crlf() {
    let original = fixture("crlf.md");
    let mut model = open(&original);
    type_after(&mut model, "Windows file", " edited");
    let saved = save(&original, &model);
    assert_eq!(saved, original.replace("Windows file", "Windows file edited"));
}

#[test]
fn new_paragraph_at_end_gets_final_newline() {
    let original = fixture("canonical.md");
    let mut model = open(&original);
    type_after(&mut model, "b", "\nновый абзац");
    let saved = save(&original, &model);
    assert!(same_document(&saved, &model.source(), &canonicalize));
    assert!(saved.ends_with("новый абзац\n"), "{saved:?}");
    assert!(saved.starts_with("# Plain\n\nNothing special here.\n"), "{saved:?}");
}

#[test]
fn math_block_is_editable_and_keeps_dollar_fences() {
    let original = "Текст\n\n$$\nE = mc^2\n$$\n\nПосле\n";
    let mut model = open(original);
    let kinds: Vec<_> = model.document().leaves().map(|l| l.kind()).collect();
    assert!(
        kinds.contains(&markdown_editor::BlockKind::CodeBlock),
        "math is an editable code block: {kinds:?}"
    );
    type_after(&mut model, "E = mc^2", " + 1");
    let saved = save(original, &model);
    assert_eq!(saved, "Текст\n\n$$\nE = mc^2 + 1\n$$\n\nПосле\n");
}

#[test]
fn math_fence_and_inline_math_keep_their_spelling() {
    let original = "```math\nx^2\n```\n\nСтрока с $a+b$ и ценой \\$5.\n";
    let mut model = open(original);
    type_after(&mut model, "x^2", "+1");
    type_after(&mut model, "Строка", " правка");
    let saved = save(original, &model);
    assert_eq!(saved, "```math\nx^2+1\n```\n\nСтрока с $a+b$ и ценой \\$5. правка\n");
}
