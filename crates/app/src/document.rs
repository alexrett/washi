//! One open document: an editor, its file and its save state. A tab.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::component::input::{EditorState, InputEvent, RangeDecoration, RangeDecorationCollection, RangeDecorationStyle};
use gpui_kit::*;
use markdown_editor::{
    BlockEditorEvent, BlockEditorState, BlockKind, BlockPosition, BlockSelection, CaretObject, ClipboardPolicy,
    PasteRequest, SearchStatus,
};
use note_core::session::{Caret, RestoredText, TabRecord};
use note_core::filekind::{self, FileKind};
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
    /// ⌘-click on a link.
    LinkClicked(SharedString),
    /// The link under the mouse (`None`: off links).
    LinkHovered(Option<SharedString>),
    /// A key for the completion list (Enter, Tab, ↑, ↓).
    CompletionKey(markdown_editor::CompletionKey),
    /// Right click on the page: where, and the misspelled word under it
    /// (leaf, range, word).
    ContextMenu(Point<Pixels>, Option<(markdown_editor::BlockId, std::ops::Range<usize>, String)>),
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
    /// A text file that isn't Markdown (HTML, JSON, …): shown only in the
    /// source view, highlighted as this language, never parsed as Markdown.
    pub text_only: Option<&'static str>,
    /// The text whose spelling a WYSIWYG save keeps for untouched blocks:
    /// the file text, or what was last typed in source mode.
    spelling: String,
    /// The panel editing the link, picture or HTML at the caret.
    pub inspector: Option<Entity<crate::inspector::Inspector>>,
    /// Find in source mode.
    source_find: Option<SourceFind>,
    /// The Markdown beside the page in a split window.
    pub mirror: Option<Mirror>,
}

/// How long typing pauses before the Markdown beside the page and the page
/// catch up with each other.
const MIRROR_DELAY: Duration = Duration::from_millis(300);

/// The Markdown beside the page, editable: typed in, it goes into the page
/// after a pause; the page edited, it follows.
pub struct Mirror {
    pub state: Entity<EditorState>,
    /// Typed in, and not yet in the page.
    leads: bool,
    task: Option<Task<()>>,
    _subscription: Subscription,
}

/// A search over the source view's text.
struct SourceFind {
    query: String,
    case_sensitive: bool,
    /// The source view's edit count `matches` were found at.
    seq: Option<u64>,
    matches: Vec<std::ops::Range<usize>>,
    paint: RangeDecorationCollection,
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
            // Pastes come to us first: HTML/RTF → Markdown, images → files.
            state.set_clipboard_policy(ClipboardPolicy::Host);
            state
        });
        cx.subscribe_in(&editor, window, |this, _, event: &BlockEditorEvent, window, cx| match event {
            BlockEditorEvent::Changed { revision, .. } => {
                this.revision = *revision;
                this.refresh_mirror(window, cx);
                cx.emit(DocumentEvent::Edited);
                cx.emit(DocumentEvent::CaretMoved);
                this.sync_inspector(false, window, cx);
                cx.notify();
            }
            BlockEditorEvent::SelectionChanged => {
                cx.emit(DocumentEvent::CaretMoved);
                this.sync_inspector(false, window, cx);
            }
            // ⌘K: edit the link (or picture, HTML) at the caret, or make one.
            BlockEditorEvent::EditLinkRequested { .. } => this.sync_inspector(true, window, cx),
            BlockEditorEvent::LinkClicked { url } => cx.emit(DocumentEvent::LinkClicked(url.clone())),
            BlockEditorEvent::LinkHovered { url } => cx.emit(DocumentEvent::LinkHovered(url.clone())),
            BlockEditorEvent::CompletionKey(key) => cx.emit(DocumentEvent::CompletionKey(*key)),
            BlockEditorEvent::ContextMenu { at, misspelled } => {
                cx.emit(DocumentEvent::ContextMenu(*at, misspelled.clone()))
            }
            BlockEditorEvent::PasteRequested { request, item } => this.paste(request, item, cx),
            BlockEditorEvent::Copied { markdown } => {
                // Other apps get formatting; the plain text stays Markdown.
                crate::pasteboard::add_html(&note_core::paste::markdown_to_html(markdown));
            }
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
            text_only: None,
            spelling: String::new(),
            inspector: None,
            source_find: None,
            mirror: None,
        }
    }

    pub fn untitled(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::untitled_with(id, "", window, cx)
    }

    /// An untitled document with `text` in it, unsaved (none when empty).
    pub fn untitled_with(id: String, text: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self::with_editor(id, window, cx);
        this.set_text("", cx);
        this.mark_saved();
        if !text.is_empty() {
            this.set_text(text, cx);
        }
        this
    }

    pub fn open(id: String, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Result<Self, String> {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut this = Self::with_editor(id, window, cx);
        let text = match filekind::classify(&path, bytes) {
            FileKind::Markdown(text) => {
                this.set_text(&text, cx);
                text
            }
            FileKind::Text { text, language } => {
                this.text_only = Some(language);
                this.enter_source(text.clone(), window, cx);
                text
            }
            FileKind::Binary => {
                let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                return Err(format!("{name}: {}", l10n::t("status.not_text")));
            }
        };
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
        this.text_only = record
            .path
            .as_deref()
            .filter(|p| !filekind::is_markdown_path(p))
            .map(filekind::language_for);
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
        if record.source_mode || this.text_only.is_some() {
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

    /// Read the text again (a setting changed how it parses, `^x^` say).
    /// A clean document stays clean; the undo history starts over.
    pub fn reparse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.source_view.is_some() {
            return;
        }
        let dirty = self.is_dirty();
        let caret = self.caret(cx);
        let text = if dirty || self.base.is_empty() { self.editor.read(cx).source() } else { self.base.clone() };
        self.set_text(&text, cx);
        if !dirty {
            self.mark_saved();
        }
        if let Some(caret) = caret {
            self.set_caret(caret, false, window, cx);
        }
        cx.notify();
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

    // ---- find and replace ---------------------------------------------------
    //
    // The WYSIWYG view finds in what the reader sees (the editor's search).
    // Source mode finds in the Markdown here: the code editor's own search
    // folds only ASCII case, so "Кот" would miss "кот".

    /// Search the text shown: the page in WYSIWYG, the Markdown in source
    /// mode. An empty query ends the search.
    pub fn find(&mut self, query: &str, case_sensitive: bool, cx: &mut Context<Self>) -> SearchStatus {
        let Some(state) = self.source_view.as_ref().map(|v| v.state.clone()) else {
            return self.editor.update(cx, |state, cx| state.set_search(query, case_sensitive, cx));
        };
        if query.is_empty() {
            self.end_find(cx);
            return SearchStatus::default();
        }
        let find = match self.source_find.take() {
            Some(find) => find,
            None => SourceFind {
                query: String::new(),
                case_sensitive,
                seq: None,
                matches: Vec::new(),
                paint: state.update(cx, |s, cx| s.create_range_decorations_collection(Vec::new(), cx)),
            },
        };
        self.source_find = Some(SourceFind { query: query.to_string(), case_sensitive, seq: None, ..find });
        let matches = self.source_matches(cx);
        let from = state.read(cx).selected_range().start;
        let index = matches.iter().position(|m| m.start >= from).or((!matches.is_empty()).then_some(0));
        self.select_source_match(index, cx)
    }

    /// Where the search stands now (after an edit, say).
    pub fn find_status(&mut self, cx: &mut Context<Self>) -> SearchStatus {
        if self.source_view.is_none() {
            return self.editor.update(cx, |state, _| state.search_status());
        }
        let matches = self.source_matches(cx);
        self.paint_source_matches(cx);
        SearchStatus { current: self.selected_source_match(&matches, cx), total: matches.len() }
    }

    pub fn find_step(&mut self, forward: bool, cx: &mut Context<Self>) -> SearchStatus {
        if self.source_view.is_none() {
            return self.editor.update(cx, |state, cx| state.search_step(forward, cx));
        }
        let matches = self.source_matches(cx);
        let n = matches.len();
        if n == 0 {
            return SearchStatus::default();
        }
        let index = match self.selected_source_match(&matches, cx) {
            Some(i) if forward => (i + 1) % n,
            Some(i) => (i + n - 1) % n,
            None => {
                let sel = self.source_view.as_ref().map_or(0..0, |v| v.state.read(cx).selected_range());
                if forward {
                    matches.iter().position(|m| m.start >= sel.end).unwrap_or(0)
                } else {
                    matches.iter().rposition(|m| m.end <= sel.start).unwrap_or(n - 1)
                }
            }
        };
        self.select_source_match(Some(index), cx)
    }

    /// Replace the current match and go to the next.
    pub fn replace_match(&mut self, replacement: &str, window: &mut Window, cx: &mut Context<Self>) -> SearchStatus {
        let Some(state) = self.source_view.as_ref().map(|v| v.state.clone()) else {
            return self.editor.update(cx, |state, cx| state.search_replace(replacement, cx));
        };
        let matches = self.source_matches(cx);
        if self.selected_source_match(&matches, cx).is_none() {
            return self.find_step(true, cx);
        }
        let replacement = replacement.to_string();
        state.update(cx, |s, cx| s.replace(replacement, window, cx));
        if let Some(find) = self.source_find.as_mut() {
            find.seq = None;
        }
        let matches = self.source_matches(cx);
        let after = state.read(cx).selected_range().end;
        let next = matches.iter().position(|m| m.start >= after).or((!matches.is_empty()).then_some(0));
        self.select_source_match(next, cx)
    }

    /// Replace every match (one undo step); returns how many.
    pub fn replace_all_matches(&mut self, replacement: &str, window: &mut Window, cx: &mut Context<Self>) -> usize {
        let Some(state) = self.source_view.as_ref().map(|v| v.state.clone()) else {
            return self.editor.update(cx, |state, cx| state.search_replace_all(replacement, cx));
        };
        let matches = self.source_matches(cx);
        if matches.is_empty() {
            return 0;
        }
        let mut text = state.read(cx).value().to_string();
        for m in matches.iter().rev() {
            text.replace_range(m.clone(), replacement);
        }
        state.update(cx, |s, cx| s.replace_all(text, window, cx));
        if let Some(find) = self.source_find.as_mut() {
            find.seq = None;
        }
        self.find_status(cx);
        matches.len()
    }

    /// No more highlights, in either view.
    pub fn end_find(&mut self, cx: &mut Context<Self>) {
        if let Some(find) = self.source_find.take() {
            find.paint.dispose(cx);
        }
        self.editor.update(cx, |state, cx| state.clear_search(cx));
    }

    /// The source-mode matches, found again when the text changed.
    fn source_matches(&mut self, cx: &mut Context<Self>) -> Vec<std::ops::Range<usize>> {
        let (Some(view), Some(find)) = (self.source_view.as_ref(), self.source_find.as_mut()) else {
            return Vec::new();
        };
        if find.seq != Some(view.seq) {
            let text = view.state.read(cx).value().to_string();
            find.matches = note_core::search::find_all(&text, &find.query, find.case_sensitive);
            find.seq = Some(view.seq);
        }
        find.matches.clone()
    }

    fn selected_source_match(&self, matches: &[std::ops::Range<usize>], cx: &App) -> Option<usize> {
        let selected = self.source_view.as_ref()?.state.read(cx).selected_range();
        matches.iter().position(|m| *m == selected)
    }

    fn select_source_match(&mut self, index: Option<usize>, cx: &mut Context<Self>) -> SearchStatus {
        let matches = self.source_matches(cx);
        if let (Some(m), Some(view)) = (index.and_then(|i| matches.get(i)), self.source_view.as_ref()) {
            let range = m.clone();
            view.state.update(cx, |s, cx| s.set_selected_range(range, cx));
        }
        self.paint_source_matches(cx);
        SearchStatus { current: self.selected_source_match(&matches, cx), total: matches.len() }
    }

    fn paint_source_matches(&mut self, cx: &mut Context<Self>) {
        let matches = self.source_matches(cx);
        let current = self.selected_source_match(&matches, cx);
        let Some(find) = self.source_find.as_ref() else { return };
        let decorations = matches
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let color = if Some(i) == current { hsla(30. / 360., 1., 0.55, 0.85) } else { hsla(42. / 360., 0.95, 0.55, 0.38) };
                RangeDecoration::new(m.clone()).with_style(RangeDecorationStyle::Fill).with_color(color)
            })
            .collect();
        find.paint.set(decorations, cx);
    }

    /// The selected text when it is short and on one line: what ⌘F
    /// searches for.
    pub fn selection_for_find(&self, cx: &App) -> Option<String> {
        let text = match &self.source_view {
            Some(view) => view.state.read(cx).selected_value().to_string(),
            None => {
                let state = self.editor.read(cx);
                let BlockSelection::Text { anchor, head } = state.selection() else { return None };
                if anchor.block != head.block || anchor.offset == head.offset {
                    return None;
                }
                let leaf = state.model().document().leaves().find(|l| l.id() == anchor.block)?;
                let text = leaf.text()?;
                let (lo, hi) = (anchor.offset.min(head.offset), anchor.offset.max(head.offset));
                text.get(lo..hi)?.replace('\u{FFFC}', "")
            }
        };
        (!text.trim().is_empty() && !text.contains('\n') && text.chars().count() <= 200).then_some(text)
    }

    /// Jump to a folder-search result: the match at byte range `at` of the
    /// file, found again in the text shown and selected.
    pub fn reveal_match(&mut self, query: &str, case_sensitive: bool, at: std::ops::Range<usize>, cx: &mut Context<Self>) -> SearchStatus {
        if self.source_view.is_some() {
            self.find(query, case_sensitive, cx);
            let matches = self.source_matches(cx);
            let index = matches.iter().position(|m| m.start >= at.start);
            return self.select_source_match(index, cx);
        }
        // The offsets are the file's; an edited document is close enough.
        let text = if self.is_dirty() || self.base.is_empty() { self.source(cx) } else { self.base.clone() };
        let blocks = note_core::blocks::top_level_blocks(&text);
        let top = blocks.iter().position(|b| b.end > at.start).unwrap_or(blocks.len().saturating_sub(1));
        let block_start = blocks.get(top).map_or(0, |b| b.start);
        let nth = text
            .get(block_start..at.start)
            .map_or(0, |before| note_core::search::find_all(before, query, case_sensitive).len());
        self.editor.update(cx, |state, cx| {
            state.set_search(query, case_sensitive, cx);
            state.search_select_in_block(top, nth, cx)
        })
    }

    // ---- source mode -------------------------------------------------------

    /// Show, keep or hide the panel for what is at the caret. `explicit`
    /// (⌘K) opens it even with nothing there (a new link) and puts the
    /// caret in it.
    fn sync_inspector(&mut self, explicit: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.source_view.is_some() {
            self.inspector = None;
            return;
        }
        let mut object = self.editor.read(cx).object_at_caret();
        // HTML and front matter open their source panel on a double click
        // or ⌘K only; a single click (on a video card, say) leaves it shut.
        // An inline `<img>` is a picture: its panel opens as a picture's does.
        if !explicit
            && match &object {
                Some(CaretObject::Block { source, .. } | CaretObject::Atom { source, .. }) => {
                    crate::inspector::lone_img(source).is_none()
                }
                _ => false,
            }
        {
            object = None;
        }
        let current = self.inspector.as_ref().map(|i| i.read(cx).object.clone());
        if object.is_none() && !explicit {
            if current.is_some() {
                self.inspector = None;
                cx.notify();
            }
            return;
        }
        if !explicit && current.as_ref() == Some(&object) {
            return;
        }
        let (doc, editor) = (cx.entity().downgrade(), self.editor.clone());
        let inspector = cx.new(|cx| crate::inspector::Inspector::new(object, editor, doc, window, cx));
        if explicit {
            let field = inspector.read(cx).first_field(cx);
            window.focus(&field, cx);
        }
        self.inspector = Some(inspector);
        cx.notify();
    }

    fn enter_source(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.inspector = None;
        let state = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language(self.text_only.unwrap_or("markdown"))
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
        self.source_find = None;
        self.source_view = Some(SourceView {
            state,
            entry_text: text,
            seq: 0,
            saved_seq: 0,
            _subscription: subscription,
        });
    }

    // ---- the Markdown beside the page ----------------------------------------

    /// Show the Markdown beside the page (a split window). Not in source
    /// mode, which shows it instead of the page.
    pub fn open_mirror(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mirror.is_some() || self.text_only.is_some() {
            return;
        }
        if self.source_view.is_some() {
            self.toggle_source(window, cx);
        }
        let text = self.file_text(cx);
        let state = cx.new(|cx| {
            let mut state = EditorState::new(window, cx).language("markdown").line_number(false).soft_wrap(true);
            state.set_value(text, window, cx);
            state
        });
        let subscription = cx.subscribe_in(&state, window, |this, state, event: &InputEvent, window, cx| {
            // Typed here, not filled in from the page.
            if let InputEvent::Change = event
                && state.read(cx).focus_handle(cx).is_focused(window)
                && let Some(mirror) = this.mirror.as_mut()
            {
                mirror.leads = true;
                mirror.task = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(MIRROR_DELAY).await;
                    let _ = this.update(cx, |this, cx| this.apply_mirror(cx));
                }));
            }
        });
        self.mirror = Some(Mirror { state, leads: false, task: None, _subscription: subscription });
        cx.notify();
    }

    pub fn close_mirror(&mut self, cx: &mut Context<Self>) {
        self.apply_mirror(cx);
        self.mirror = None;
        cx.notify();
    }

    /// The Markdown typed beside the page, into the page.
    fn apply_mirror(&mut self, cx: &mut Context<Self>) {
        let Some(mirror) = self.mirror.as_mut() else { return };
        if !std::mem::take(&mut mirror.leads) {
            return;
        }
        let text = mirror.state.read(cx).value().to_string();
        self.set_text(&text, cx);
        // The file is written as typed there, as source mode would.
        self.spelling = text.clone();
        if self.revision == self.saved_revision && text != self.base {
            self.restored_dirty = true;
        }
        cx.emit(DocumentEvent::Edited);
        cx.notify();
    }

    /// The page changed: the Markdown beside it follows, unless it is being
    /// typed in.
    fn refresh_mirror(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mirror) = self.mirror.as_mut() else { return };
        if mirror.leads || mirror.state.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        let state = mirror.state.clone();
        mirror.task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(MIRROR_DELAY).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.mirror.as_ref().is_none_or(|m| m.leads) {
                    return;
                }
                let text = this.file_text(cx);
                state.update(cx, |state, cx| {
                    if state.value() != text.as_str() {
                        state.set_value(text, window, cx);
                    }
                });
            });
        }));
    }

    /// Switch between WYSIWYG and source. Source shows the text exactly as
    /// it would be saved; leaving it loads the edited text back.
    pub fn toggle_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.text_only.is_some() {
            return;
        }
        self.source_find = None;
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
            .unwrap_or_else(|| l10n::t("document.untitled").into())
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
        let mut text = self.file_text(cx);
        // Images pasted while the document had no folder live in the app's
        // assets folder; now they move next to the document.
        let adopted = adopt_loose_images(&mut text, &path);
        fsio::write_atomic(&path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        if adopted {
            if let Some(view) = &self.source_view {
                let state = view.state.clone();
                let value = text.clone();
                cx.defer(move |cx| {
                    if let Some(window) = cx.active_window() {
                        let _ = window.update(cx, |_, window, cx| {
                            state.update(cx, |s, cx| s.set_value(value, window, cx))
                        });
                    }
                });
            }
            self.set_text(&text, cx);
        }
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

    // ---- rich paste ---------------------------------------------------------

    /// Resolve a paste the editor handed to us.
    fn paste(&mut self, request: &PasteRequest, item: &ClipboardItem, cx: &mut Context<Self>) {
        let editor = self.editor.clone();
        let text = item.text();
        let own_copy = item.metadata().is_some();
        if own_copy || BlockEditorState::is_plain_paste(request) {
            editor.update(cx, |s, cx| s.apply_paste(request, text.as_deref(), cx));
            return;
        }
        let image = item.entries().iter().find_map(|e| match e {
            ClipboardEntry::Image(image) => Some(image.clone()),
            _ => None,
        });
        if let Some(image) = image
            && text.as_deref().is_none_or(|t| t.trim().is_empty())
        {
            match self.save_pasted_image(&image) {
                Ok(link) => {
                    let markdown = format!("![]({link})");
                    editor.update(cx, |s, cx| s.apply_paste_markdown(request, &markdown, cx));
                }
                Err(e) => {
                    eprintln!("washi: cannot save pasted image: {e}");
                    editor.update(cx, |s, cx| s.apply_paste(request, None, cx));
                }
            }
            return;
        }
        // Cells from a spreadsheet (or a Word table) arrive as tab-separated
        // rows: a table, rather than their HTML's styling.
        let in_code = matches!(editor.read(cx).block_kind_at_caret(), Some(BlockKind::CodeBlock));
        if let Some(table) = text.as_deref().filter(|_| !in_code).and_then(note_core::paste::tsv_to_table) {
            editor.update(cx, |s, cx| s.apply_paste_markdown(request, &table, cx));
            return;
        }
        let html = crate::pasteboard::read_html().or_else(crate::pasteboard::read_rtf_as_html);
        let markdown = html
            .map(|html| note_core::paste::html_to_markdown(&html))
            .filter(|md| !md.trim().is_empty());
        editor.update(cx, |s, cx| match markdown {
            Some(markdown) => s.apply_paste_markdown(request, &markdown, cx),
            None => s.apply_paste(request, text.as_deref(), cx),
        });
    }

    /// Files dropped on the page at window point `at`, or put at the caret
    /// (`None`: Insert → Picture…): pictures are shown (copied into
    /// `assets/` next to the document unless they are already in its
    /// folder), other files are linked.
    pub fn insert_files(&mut self, files: &[PathBuf], at: Option<Point<Pixels>>, window: &mut Window, cx: &mut Context<Self>) {
        let dir = self.path.as_deref().and_then(Path::parent).map(Path::to_path_buf);
        let mut parts = Vec::new();
        for file in files {
            let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if is_picture(file) {
                match self.adopt_picture(file) {
                    Ok(link) => {
                        let alt = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        parts.push(crate::inspector::image_markdown(&link, &alt, None));
                    }
                    Err(e) => eprintln!("washi: cannot copy {}: {e}", file.display()),
                }
            } else {
                let link = match &dir {
                    Some(dir) => relative_link(dir, file),
                    None => file.to_string_lossy().into_owned(),
                };
                parts.push(format!(
                    "[{}]({})",
                    crate::inspector::escape_text(&name),
                    crate::inspector::destination(&link)
                ));
            }
        }
        if parts.is_empty() {
            return;
        }
        let pictures = files.iter().all(|f| is_picture(f));
        let markdown = parts.join(if pictures { "\n\n" } else { " " });
        if let Some(view) = &self.source_view {
            view.state.update(cx, |state, cx| state.replace(markdown, window, cx));
            return;
        }
        self.editor.update(cx, |state, cx| {
            if let Some(at) = at {
                state.place_caret_at(at, cx);
            }
            if let Ok(capture) = state.capture_selection() {
                let _ = state.replace_captured_markdown(&capture, &markdown, cx);
            }
        });
    }

    /// The link to a dropped picture: as it is when it lies in the
    /// document's folder, else a copy in `assets/` (the app's for an
    /// untitled document, moved next to it on save).
    fn adopt_picture(&self, file: &Path) -> std::io::Result<String> {
        if let Some(dir) = self.path.as_deref().and_then(Path::parent)
            && file.starts_with(dir)
        {
            return Ok(relative_link(dir, file));
        }
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
        let (assets, relative) = match self.path.as_deref().and_then(Path::parent) {
            Some(parent) => (parent.join("assets"), true),
            None => (crate::data_dir().join("assets"), false),
        };
        std::fs::create_dir_all(&assets)?;
        let target = unique_path(&assets, &name);
        std::fs::copy(file, &target)?;
        let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or(name);
        Ok(if relative {
            format!("assets/{name}")
        } else {
            loose_link(&target)
        })
    }

    /// Save a pasted image next to the document, in `assets/`, and return
    /// the link to put in the Markdown (relative when the document has a
    /// folder, absolute for an untitled document).
    fn save_pasted_image(&self, image: &Image) -> std::io::Result<String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let name = format!("image-{stamp}.{}", image.format.extension());
        let (dir, relative) = match self.path.as_deref().and_then(Path::parent) {
            Some(parent) => (parent.join("assets"), true),
            None => (crate::data_dir().join("assets"), false),
        };
        std::fs::create_dir_all(&dir)?;
        let file = dir.join(&name);
        fsio::write_atomic(&file, &image.bytes)?;
        Ok(if relative {
            format!("assets/{name}")
        } else {
            loose_link(&file)
        })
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
    /// Whether the caret is in this document (its WYSIWYG editor or its
    /// source view), not in some other field of the window.
    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        match &self.source_view {
            Some(view) => view.state.read(cx).focus_handle(cx).contains_focused(window, cx),
            None => self.editor.read(cx).focus_handle(cx).contains_focused(window, cx),
        }
    }

    /// The focus of whichever editor shows this document.
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.source_view {
            Some(view) => view.state.read(cx).focus_handle(cx),
            None => self.editor.read(cx).focus_handle(cx),
        }
    }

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

/// The absolute link to a picture in the app's assets folder: with `/`
/// on Windows too (which Windows reads as well), so `adopt_loose_images`
/// finds it, and spaces as `%20`.
fn loose_link(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = if cfg!(windows) { text.replace('\\', "/") } else { text.into_owned() };
    text.replace(' ', "%20")
}

/// Move images from the app's assets folder (pasted into an untitled
/// document) into `assets/` next to `path`, rewriting their links to
/// relative ones. Returns whether anything changed.
/// Download the web picture at `url` into `assets/` next to the document
/// at `doc` (the app's assets folder for an untitled one, moved on save);
/// returns the link to use instead. Blocks: call off the main thread.
pub fn save_web_picture(url: &str, doc: Option<&Path>) -> Result<String, String> {
    let (dir, relative) = match doc.and_then(Path::parent) {
        Some(parent) => (parent.join("assets"), true),
        None => (crate::data_dir().join("assets"), false),
    };
    let target = washi_shared::markup::download_picture(url, &dir)?;
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(if relative { format!("assets/{name}") } else { loose_link(&target) })
}




pub use washi_shared::markup::is_picture;
use washi_shared::markup::{relative_link, unique_path};

fn adopt_loose_images(text: &mut String, path: &Path) -> bool {
    let loose = crate::data_dir().join("assets");
    let prefix = loose_link(&loose);
    let Some(dir) = path.parent() else { return false };
    let mut changed = false;
    while let Some(start) = text.find(&format!("{prefix}/")) {
        let rest = &text[start + prefix.len() + 1..];
        let name: String = rest.chars().take_while(|c| !matches!(c, ')' | ' ' | '"' | '>')).collect();
        let source = loose.join(&name);
        let target_dir = dir.join("assets");
        if std::fs::create_dir_all(&target_dir).is_err()
            || std::fs::copy(&source, target_dir.join(&name)).is_err()
        {
            break;
        }
        let _ = std::fs::remove_file(&source);
        text.replace_range(start..start + prefix.len() + 1 + name.len(), &format!("assets/{name}"));
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::{adopt_loose_images, loose_link, relative_link};
    use std::path::Path;

    #[test]
    fn relative_links() {
        assert_eq!(relative_link(Path::new("/a/b"), Path::new("/a/b/c/d.png")), "c/d.png");
        assert_eq!(relative_link(Path::new("/a/b"), Path::new("/a/x/y.pdf")), "../x/y.pdf");
    }

    #[test]
    fn loose_images_move_next_to_the_document() {
        // Without a configured data dir, data_dir() is the temp dir.
        let loose = crate::data_dir().join("assets");
        std::fs::create_dir_all(&loose).unwrap();
        let name = format!("image-test-{}.png", std::process::id());
        std::fs::write(loose.join(&name), b"png").unwrap();
        let doc_dir = std::env::temp_dir().join(format!("nw-adopt-{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        let link = loose_link(&loose.join(&name));
        let mut text = format!("Текст ![]({link}) и [ссылка](https://e.com)\n");
        assert!(adopt_loose_images(&mut text, &doc_dir.join("note.md")));
        assert_eq!(text, format!("Текст ![](assets/{name}) и [ссылка](https://e.com)\n"));
        assert!(doc_dir.join("assets").join(&name).exists());
        assert!(!loose.join(&name).exists());
        assert!(!adopt_loose_images(&mut text, &doc_dir.join("note.md")));
        std::fs::remove_dir_all(&doc_dir).unwrap();
    }
}

