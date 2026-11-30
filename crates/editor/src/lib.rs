//! A block-based WYSIWYG Markdown editor for GPUI, built on gpui-kit's
//! public editor host API (`gpui_kit::base::text::editor_host`).
//!
//! The design began as a spike in
//! [longbridge/gpui-kit#3049](https://github.com/longbridge/gpui-kit/pull/3049)
//! and [#3566](https://github.com/longbridge/gpui-kit/pull/3566); see
//! `docs/design.md`. Call [`init`] once, after `gpui_kit::init`.
//!
//! - [`BlockEditorModel`]: the headless model. It has stable [`BlockId`]s,
//!   validated [`BlockPosition`]s, normalized inline mark runs, invertible
//!   steps grouped into transactions, undo coalescing, commands on nested
//!   blocks ([`EditorCommand`]), and a Markdown serializer.
//! - [`BlockEditorState`]: the entity that owns a model, focus, IME and
//!   key bindings, and emits [`BlockEditorEvent`]s.
//! - [`BlockEditor`]: the view. It renders through gpui-kit's own text
//!   renderer (a direct model-to-node projection) and culls off-screen blocks.
//!
//! ```ignore
//! let scroll = ScrollHandle::new();
//! let editor = cx.new(|cx| {
//!     let mut state = BlockEditorState::new(window, cx).with_source("# Hello");
//!     // Optional: keep the caret in view inside your scroll container.
//!     state.set_scroll_handle(scroll.clone());
//!     state
//! });
//! cx.subscribe(&editor, |_, editor, event: &BlockEditorEvent, cx| {
//!     if let BlockEditorEvent::Changed { .. } = event {
//!         let markdown = editor.read(cx).source();
//!     }
//! });
//! // in render:
//! div().id("doc").overflow_y_scroll().track_scroll(&scroll)
//!     .child(BlockEditor::new(&editor))
//! ```
//!
//! Keys: Enter, Backspace/Delete, arrows/Home/End (+Shift), Cmd/Ctrl+A, B, I,
//! E, Z, Shift+Z, C, X, V, and Shift+V (plain paste); Tab/Shift+Tab indent
//! list items; Cmd/Ctrl+Alt+0 makes the block (or each selected block) a
//! paragraph. Input rules: `# `..`###### `, `- `, `* `, `+ `, `1. `.
//! The scroll handle is optional: without it, blocks outside the visible
//! area are still culled, but moving the caret never scrolls (a no-op).

// Resolve existing GPUI paths and macro expansions through the Kit facade.
extern crate gpui_kit as gpui;

pub mod alert;
pub mod html;
pub use html::set_scripts;
mod codeblock;
mod command;
mod cull;
mod direct;
mod document;
mod editor;
mod element;
mod frame;
mod host;
mod id;
mod import;
mod inline;
mod input_rule;
mod kind;
mod markdown_source;
mod marks;
mod order;
mod position;
pub mod preview;
mod projection;
mod search;
mod selection;
mod serialize;
mod slice;
mod spell;
mod state;
mod step;
mod style;
mod support;
pub(crate) mod table;
mod table_ui;
mod transaction;
mod typing;
mod undo;

#[cfg(test)]
mod tests;

pub mod component;
mod toolbar;

pub use command::{CommandError, EditorCommand};
pub use document::{BlockRef, DocumentRef};
pub use editor::BlockEditorModel;
pub use element::BlockEditor;
pub use gpui_kit::base::text::editor_host::ColumnAlign;
pub use input_rule::InputRule;
/// Shows or hides the optional toolbar. Unbound by default; bind it in the
/// `"BlockEditor"` key context, e.g. `KeyBinding::new("cmd-shift-t", ToggleToolbar, Some("BlockEditor"))`.
pub use state::ToggleToolbar;
pub use state::{BlockEditorEvent, BlockEditorState, CaretObject, ClipboardPolicy, CompletionKey, PasteRequest, SubmitPolicy};
pub use codeblock::CodeBlockAtCaret;
pub use search::SearchStatus;
pub use spell::SpellChecker;
pub use typing::TypingOptions;
pub use style::BlockEditorStyle;
pub use table::{TableEdit, TableLine};
pub use toolbar::EditorToolbar;

/// Parser extensions the app uses everywhere (fork): GFM and math, plus
/// YAML/TOML front matter so it is kept as a verbatim atom.
pub fn extensions() -> gpui_kit::base::text::MarkdownExtensions {
    preview::extend(gpui_kit::base::text::MarkdownExtensions::default().frontmatter())
}

/// The model's canonical Markdown for `source` (fork): parse with
/// [`extensions`] and serialize. A source-preserving save compares blocks in
/// this form to tell edited blocks from untouched ones. If the source does
/// not parse, it is returned unchanged.
pub fn canonicalize(source: &str) -> String {
    match BlockEditorModel::from_markdown(source, extensions()) {
        Ok(model) => model.source(),
        Err(_) => source.to_string(),
    }
}

/// Registers the editor's key bindings. Call once at startup, after `gpui_kit::init`.
pub fn init(cx: &mut gpui::App) {
    state::init(cx);
}
/// gpui-kit's own layers first (theme, global state), then the editor.
#[cfg(test)]
pub(crate) fn init_for_tests(cx: &mut gpui::App) {
    gpui_kit::init(cx);
    init(cx);
}

pub use id::BlockId;
pub use kind::BlockKind;
pub use marks::{MarkChange, MarkKind, MarkSet, MarkState};
pub use position::{Affinity, BlockPosition, PositionError};
pub use selection::{BlockSelection, SelectionError};
pub use transaction::{EditOrigin, Transaction};

pub use host::{CapturedRange, CapturedRangeError, SourceSnapshot};

/// Whether image atoms may load resources while the editor presents them.
/// `Placeholder` keeps the atomic document, source and selection but never
/// resolves URLs, decodes data, reads paths or creates image elements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImagePolicy {
    #[default]
    Load,
    Placeholder,
}
