//! One open document: an editor, its file and its save state. A tab.

use std::path::{Path, PathBuf};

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
}

impl Document {
    fn with_editor(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut state = BlockEditorState::new(window, cx);
            state.set_scroll_handle(scroll.clone());
            state
        });
        cx.subscribe(&editor, |this, _, event: &BlockEditorEvent, cx| {
            if let BlockEditorEvent::Changed { revision, .. } = event {
                this.revision = *revision;
                cx.emit(DocumentEvent::Edited);
                cx.notify();
            }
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
        this.restore_caret(record, window, cx);
        Ok(this)
    }

    fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let _ = self.editor.update(cx, |state, cx| state.set_source(text, cx));
        self.revision = self.editor.read(cx).revision();
    }

    fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
        self.restored_dirty = false;
    }

    pub fn is_dirty(&self) -> bool {
        self.restored_dirty || self.revision != self.saved_revision
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// An untitled document nobody typed into: reused when a file is opened.
    pub fn is_blank(&self, cx: &App) -> bool {
        self.path.is_none() && !self.is_dirty() && self.editor.read(cx).source().trim().is_empty()
    }

    pub fn title(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Без имени".into())
    }

    pub fn source(&self, cx: &App) -> String {
        self.editor.read(cx).source()
    }

    /// Write to `path` (merging into the old file text). The caller updates
    /// the session afterwards.
    pub fn save_to(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<(), String> {
        let edited = self.source(cx);
        let text = preserve::merge(&self.base, &edited, &markdown_editor::canonicalize);
        fsio::write_atomic(&path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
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
        let editor = doc.read(cx).editor.clone();
        editor.update(cx, |state, cx| state.focus(window, cx));
    }
}
