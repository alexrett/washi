//! One open document: an editor, its file and its save state. A tab.

use std::path::{Path, PathBuf};

use gpui_kit::component::input::{EditorState, InputEvent};
use gpui_kit::*;
use markdown_editor::{BlockEditorEvent, BlockEditorState, BlockKind, BlockPosition, BlockSelection};
use note_core::session::{Caret, RestoredText, TabRecord};
use note_core::{fsio, preserve};

/// The file changed on disk while this document had unsaved edits.
#[derive(Clone, Debug)]
pub enum Conflict {
    Changed(String),
    Deleted,
}

pub enum DocumentEvent {
    /// The text changed (typing, undo, reload).
    Edited,
    /// The caret or selection moved (typewriter scrolling follows it).
    CaretMoved,
    /// Saved, renamed, reloaded or otherwise changed state the tab shows.
    StateChanged,
}

impl EventEmitter<DocumentEvent> for Document {}

pub struct Document {
    pub id: String,
    pub editor: Entity<BlockEditorState>,
    pub scroll: ScrollHandle,
    pub path: Option<PathBuf>,
    /// The file text as last read from or written to disk; saves merge the
    /// editor's document into it. Empty for an untitled document.
    pub base: String,
    saved_revision: u64,
    revision: u64,
    /// Restored with unsaved text: dirty until saved, whatever the revision.
    restored_dirty: bool,
    /// Revision last written to the session buffer.
    pub persisted_revision: Option<u64>,
    /// Whether `base` is stored next to the session buffer.
    pub base_persisted: bool,
    pub conflict: Option<Conflict>,
    /// Source mode: the Markdown text in a code editor instead of WYSIWYG.
    pub source_view: Option<SourceView>,
    /// The text whose spelling a WYSIWYG save keeps for untouched blocks:
    /// the file text, or what was last typed in source mode.
    spelling: String,
}

/// The Markdown source of a document, edited as plain text.
pub struct SourceView {
    pub state: Entity<EditorState>,
    /// The text when source mode was entered; the WYSIWYG model matches it.
    entry_text: String,
    seq: u64,
    saved_seq: u64,
    _subscription: Subscription,
}

impl Document {
    fn with_editor(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut state = BlockEditorState::new(window, cx);
            state.set_scroll_handle(scroll.clone());
            state
        });
        cx.subscribe(&editor, |this, _, event: &BlockEditorEvent, cx| match event {
            BlockEditorEvent::Changed { revision, .. } => {
                this.revision = *revision;
                cx.emit(DocumentEvent::Edited);
                cx.emit(DocumentEvent::CaretMoved);
                cx.notify();
            }
            BlockEditorEvent::SelectionChanged => cx.emit(DocumentEvent::CaretMoved),
            _ => {}
        })
        .detach();
        Self {
            id,
            editor,
            scroll,
            path: None,
            base: String::new(),
            saved_revision: 0,
            revision: 0,
            restored_dirty: false,
            persisted_revision: None,
            base_persisted: false,
            conflict: None,
            source_view: None,
            spelling: String::new(),
        }
    }

    pub fn untitled(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self::with_editor(id, window, cx);
        this.set_text("", cx);
        this.mark_saved();
        this
    }

    pub fn open(id: String, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Result<Self, String> {
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut this = Self::with_editor(id, window, cx);
        this.set_text(&text, cx);
        this.spelling = text.clone();
        this.base = text;
        this.path = Some(path);
        this.mark_saved();
        Ok(this)
    }

    /// Reopen a tab from the session. Unsaved text wins over the file; a
    /// file that changed since the unsaved text was based on it is a
    /// conflict, shown to the user.
    pub fn restore(
        record: &TabRecord,
        stored: RestoredText,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Self, String> {
        let mut this = Self::with_editor(record.id.clone(), window, cx);
        this.path = record.path.clone();
        let disk = record.path.as_deref().map(std::fs::read_to_string);
        let restored_source = if record.source_mode { stored.unsaved.clone() } else { None };
        match stored.unsaved {
            Some(unsaved) => {
                this.set_text(&unsaved, cx);
                this.mark_saved();
                this.restored_dirty = true;
                this.persisted_revision = Some(this.revision);
                match disk {
                    Some(Ok(disk)) => {
                        let base = stored.base.unwrap_or_else(|| disk.clone());
                        this.base_persisted = true;
                        if disk != base {
                            this.conflict = Some(Conflict::Changed(disk));
                        }
                        this.base = base;
                    }
                    Some(Err(_)) => {
                        this.base = stored.base.unwrap_or_default();
                        this.base_persisted = true;
                        this.conflict = Some(Conflict::Deleted);
                    }
                    None => {}
                }
            }
            None => match disk {
                Some(Ok(disk)) => {
                    this.set_text(&disk, cx);
                    this.base = disk;
                    this.mark_saved();
                }
                Some(Err(e)) => return Err(format!("{}: {e}", record.path.as_ref().unwrap().display())),
                None => {
                    this.set_text("", cx);
                    this.mark_saved();
                }
            },
        }
        this.spelling = this.base.clone();
        if record.source_mode {
            // The buffer of a tab in source mode holds its source verbatim.
            let text = if this.restored_dirty {
                this.editor.read(cx).source()
            } else {
                this.base.clone()
            };
            let text = restored_source.unwrap_or(text);
            this.enter_source(text, window, cx);
        } else {
            this.restore_caret(record, window, cx);
        }
        Ok(this)
    }

    fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let _ = self.editor.update(cx, |state, cx| state.set_source(text, cx));
        self.revision = self.editor.read(cx).revision();
    }

    fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
        self.restored_dirty = false;
        if let Some(view) = self.source_view.as_mut() {
            view.saved_seq = view.seq;
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.restored_dirty
            || self.revision != self.saved_revision
            || self.source_view.as_ref().is_some_and(|v| v.seq != v.saved_seq)
    }

    /// Changes with every edit in either mode (for session persistence).
    pub fn revision(&self) -> u64 {
        let seq = self.source_view.as_ref().map_or(0, |v| v.seq);
        self.revision.wrapping_mul(1_000_003).wrapping_add(seq)
    }

    pub fn is_source_mode(&self) -> bool {
        self.source_view.is_some()
    }

    // ---- source mode -------------------------------------------------------

    fn enter_source(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language("markdown")
                .line_number(false)
                .soft_wrap(true);
            state.set_value(text.clone(), window, cx);
            state
        });
        let subscription = cx.subscribe(&state, |this, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event
                && let Some(view) = this.source_view.as_mut()
            {
                view.seq += 1;
                cx.emit(DocumentEvent::Edited);
                cx.notify();
            }
        });
        self.source_view = Some(SourceView {
            state,
            entry_text: text,
            seq: 0,
            saved_seq: 0,
            _subscription: subscription,
        });
    }

    /// Switch between WYSIWYG and source. Source shows the text exactly as
    /// it would be saved; leaving it loads the edited text back.
    pub fn toggle_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.source_view.take() {
            None => {
                let text = self.file_text(cx);
                self.enter_source(text, window, cx);
            }
            Some(view) => {
                let text = view.state.read(cx).value().to_string();
                if text != view.entry_text {
                    let unsaved = self.restored_dirty
                        || self.revision != self.saved_revision
                        || view.seq != view.saved_seq;
                    self.set_text(&text, cx);
                    self.spelling = text;
                    if unsaved {
                        self.restored_dirty = true;
                    } else {
                        self.saved_revision = self.revision;
                    }
                }
                cx.emit(DocumentEvent::Edited);
            }
        }
        cx.emit(DocumentEvent::StateChanged);
        cx.notify();
    }

    /// The text a save writes: the source as typed in source mode, else
    /// the editor's document merged into the old spelling.
    pub fn file_text(&self, cx: &App) -> String {
        match &self.source_view {
            Some(view) => view.state.read(cx).value().to_string(),
            None => preserve::merge(
                &self.spelling,
                &self.editor.read(cx).source(),
                &markdown_editor::canonicalize,
            ),
        }
    }

    /// An untitled document nobody typed into: reused when a file is opened.
    pub fn is_blank(&self, cx: &App) -> bool {
        self.path.is_none() && !self.is_dirty() && self.source(cx).trim().is_empty()
    }

    pub fn title(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Без имени".into())
    }

    /// The text kept in the session buffer: the source in source mode, the
    /// editor's serialization otherwise (cheap; the merge waits for a save).
    pub fn source(&self, cx: &App) -> String {
        match &self.source_view {
            Some(view) => view.state.read(cx).value().to_string(),
            None => self.editor.read(cx).source(),
        }
    }

    /// Write to `path`. The caller updates the session afterwards.
    pub fn save_to(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<(), String> {
        let text = self.file_text(cx);
        fsio::write_atomic(&path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        self.spelling = text.clone();
        self.base = text;
        self.path = Some(path);
        self.mark_saved();
        self.conflict = None;
        cx.emit(DocumentEvent::StateChanged);
        cx.notify();
        Ok(())
    }

    /// The file changed on disk. Clean documents follow it; documents with
    /// unsaved edits get a conflict. Our own saves are recognised and ignored.
    pub fn on_disk_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else { return };
        match std::fs::read_to_string(&path) {
            Ok(disk) if disk == self.base => {
                if matches!(self.conflict, Some(Conflict::Deleted)) {
                    self.conflict = None;
                    cx.notify();
                }
            }
            Ok(disk) => {
                if self.is_dirty() {
                    self.conflict = Some(Conflict::Changed(disk));
                } else {
                    self.reload_text(disk, window, cx);
                }
            }
            Err(_) if !path.exists() => {
                self.conflict = Some(Conflict::Deleted);
                // Keep the text: the deletion makes it unsaved work.
                self.restored_dirty = true;
            }
            Err(_) => {}
        }
        cx.emit(DocumentEvent::StateChanged);
        cx.notify();
    }

    fn reload_text(&mut self, disk: String, window: &mut Window, cx: &mut Context<Self>) {
        let caret = self.caret(cx);
        self.set_text(&disk, cx);
        if let Some(view) = self.source_view.as_mut() {
            view.state.update(cx, |state, cx| state.set_value(disk.clone(), window, cx));
            view.entry_text = disk.clone();
        }
        self.spelling = disk.clone();
        self.base = disk;
        self.mark_saved();
        self.conflict = None;
        if let Some(caret) = caret {
            self.set_caret(caret, false, window, cx);
        }
        cx.emit(DocumentEvent::Edited);
    }

    /// Conflict resolution: take the file from disk, dropping unsaved edits.
    pub fn take_disk_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.conflict.take() {
            Some(Conflict::Changed(disk)) => self.reload_text(disk, window, cx),
            Some(Conflict::Deleted) | None => {}
        }
        cx.emit(DocumentEvent::StateChanged);
        cx.notify();
    }

    /// Conflict resolution: keep the edits; the next save overwrites the
    /// file (merging into what is on disk now).
    pub fn keep_mine(&mut self, cx: &mut Context<Self>) {
        if let Some(Conflict::Changed(disk)) = self.conflict.take() {
            self.base = disk;
            self.base_persisted = false;
            // `spelling` stays: it is the text these edits were made in.
        } else {
            self.conflict = None;
        }
        self.restored_dirty = true;
        cx.emit(DocumentEvent::StateChanged);
        cx.notify();
    }

    /// The caret as (leaf index, byte offset), stable across launches.
    pub fn caret(&self, cx: &App) -> Option<Caret> {
        let state = self.editor.read(cx);
        let caret = state.model().caret()?;
        let leaf = state
            .model()
            .document()
            .leaves()
            .position(|l| l.id() == caret.block)?;
        Some(Caret {
            leaf,
            offset: caret.offset,
        })
    }

    pub fn set_caret(&mut self, caret: Caret, reveal: bool, _window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| {
            let target = state.model().document().leaves().nth(caret.leaf).map(|leaf| {
                let text = leaf.text().unwrap_or_default();
                let mut offset = caret.offset.min(text.len());
                while offset > 0 && !text.is_char_boundary(offset) {
                    offset -= 1;
                }
                BlockPosition::new(leaf.id(), offset)
            });
            if let Some(position) = target
                && state.set_selection(BlockSelection::caret(position), cx).is_ok()
                && reveal
            {
                state.reveal_caret(cx);
            }
        });
    }

    fn restore_caret(&mut self, record: &TabRecord, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(caret) = record.caret {
            self.set_caret(caret, false, window, cx);
        }
        let scroll_y = record.scroll_y;
        let scroll = self.scroll.clone();
        // The scroll range is only known after the first layout.
        window.on_next_frame(move |_, _| scroll.set_offset(point(px(0.), px(-scroll_y))));
    }

    pub fn record(&self, cx: &App) -> TabRecord {
        TabRecord {
            id: self.id.clone(),
            path: self.path.clone(),
            caret: self.caret(cx),
            scroll_y: -f32::from(self.scroll.offset().y),
            source_mode: self.source_view.is_some(),
        }
    }

    /// Headings for the outline: (leaf index, level, text).
    pub fn headings(&self, cx: &App) -> Vec<(usize, u8, String)> {
        self.editor
            .read(cx)
            .model()
            .document()
            .leaves()
            .enumerate()
            .filter_map(|(ix, leaf)| match leaf.kind() {
                BlockKind::Heading { level } => Some((
                    ix,
                    level,
                    leaf.text().unwrap_or_default().replace('\u{FFFC}', "").trim().to_string(),
                )),
                _ => None,
            })
            .collect()
    }

    /// Move keyboard focus into this document's editor.
    pub fn focus(doc: &Entity<Self>, window: &mut Window, cx: &mut App) {
        if let Some(view) = &doc.read(cx).source_view {
            let handle = view.state.read(cx).focus_handle(cx);
            window.focus(&handle, cx);
            return;
        }
        let editor = doc.read(cx).editor.clone();
        editor.update(cx, |state, cx| state.focus(window, cx));
    }

    /// In typewriter mode: scroll so the caret line sits mid-viewport.
    pub fn center_caret(&self, cx: &App) {
        if self.source_view.is_some() {
            return;
        }
        let Some(caret) = self.editor.read(cx).caret_bounds() else { return };
        let viewport = self.scroll.bounds();
        if viewport.size.height <= px(0.) {
            return;
        }
        let target = viewport.origin.y + viewport.size.height / 2.;
        let delta = caret.center().y - target;
        if delta.abs() < px(1.) {
            return;
        }
        let offset = self.scroll.offset();
        let max = self.scroll.max_offset();
        let y = (offset.y - delta).min(px(0.)).max(-max.y);
        self.scroll.set_offset(point(offset.x, y));
    }
}
