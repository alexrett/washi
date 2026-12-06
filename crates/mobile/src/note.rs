//! An open note: its file, the editor (or its Markdown source), and a save
//! that trails the typing.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Editor, EditorState, InputEvent};
use gpui_kit::*;
use markdown_editor::{
    BlockEditor, BlockEditorEvent, BlockEditorState, BlockKind, BlockPosition, BlockSelection, ClipboardPolicy,
    PasteRequest,
};
use note_core::{fsio, preserve};

use crate::ios;
use crate::settings::Prefs;

/// Edits are written this long after the last keystroke.
const SAVE_DELAY: Duration = Duration::from_millis(600);
/// How often an open note looks at its file for changes made elsewhere
/// (another device through iCloud, a git pull, the Files app).
const WATCH_INTERVAL: Duration = Duration::from_millis(1500);
/// Split view: typing on one side shows on the other after this pause.
const MIRROR_DELAY: Duration = Duration::from_millis(300);

/// What the screen around the note needs to hear.
pub enum NoteEvent {
    /// The text changed.
    Edited,
    /// The caret moved (the format bar follows it).
    CaretMoved,
    /// A link was tapped with the link chip, or a wiki link followed.
    FollowLink(SharedString),
    /// The editor asks for the link editor (a new link, or the one at the caret).
    EditLink,
    /// Typing started or ended something the completion list reads.
    Typed,
    /// A hardware key for the open completion list.
    CompletionKey(markdown_editor::CompletionKey),
    Focus,
    Blur,
}

impl EventEmitter<NoteEvent> for Note {}

pub struct Note {
    pub path: PathBuf,
    /// The file as last read or written: saves keep untouched blocks as
    /// they were written.
    base: String,
    pub editor: Entity<BlockEditorState>,
    pub scroll: ScrollHandle,
    /// Markdown source mode: the text in a code editor.
    pub source: Option<Entity<EditorState>>,
    /// Split view: the page's Markdown beside it, edited on either side.
    pub mirror: Option<Entity<EditorState>>,
    /// The Markdown beside the page was typed in and the page is behind.
    mirror_leads: bool,
    mirror_task: Option<Task<()>>,
    mirror_subscription: Option<Subscription>,
    saved_revision: u64,
    source_dirty: bool,
    save_task: Option<Task<()>>,
    /// The file's modification time and size when last read or written.
    disk_stamp: Option<(std::time::SystemTime, u64)>,
    _watch: Task<()>,
    /// The keyboard's height at the last render: when it grows, the caret
    /// is scrolled out from under it.
    keyboard: Pixels,
    /// The window's height at the last render. Android doesn't report the
    /// keyboard as an inset: the window gets shorter instead.
    height: Pixels,
    /// The height of the chips row over the format bar (spelling guesses,
    /// link and table actions), zero when there is none.
    chips: Pixels,
    _subscriptions: Vec<Subscription>,
}

fn stamp(path: &Path) -> Option<(std::time::SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

thread_local! {
    /// The Markdown last copied from a note: pasting it back skips the
    /// HTML round trip.
    static LAST_COPY: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

impl Note {
    /// Says how tall the chips row over the format bar is; when it appears,
    /// the caret is scrolled up out from under it.
    pub fn set_chips_height(&mut self, height: Pixels, cx: &mut Context<Self>) {
        if height == self.chips {
            return;
        }
        let grew = height > self.chips;
        self.chips = height;
        if grew {
            self.editor.update(cx, |state, cx| state.reveal_caret(cx));
        }
        cx.notify();
    }

    pub fn open(path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let base = std::fs::read_to_string(&path).unwrap_or_default();
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut state = BlockEditorState::new(window, cx);
            state.set_scroll_handle(scroll.clone());
            // Pastes come to us first: HTML → Markdown, pictures → files.
            state.set_clipboard_policy(ClipboardPolicy::Host);
            let _ = state.set_source(&base, cx);
            state
        });
        let saved_revision = editor.read(cx).revision();
        let subscription = cx.subscribe_in(&editor, window, |this, _, event: &BlockEditorEvent, _window, cx| match event {
            BlockEditorEvent::Changed { .. } => {
                this.schedule_save(cx);
                cx.emit(NoteEvent::Edited);
                cx.emit(NoteEvent::Typed);
                cx.emit(NoteEvent::CaretMoved);
                cx.notify();
            }
            BlockEditorEvent::SelectionChanged => {
                cx.emit(NoteEvent::CaretMoved);
                cx.notify();
            }
            BlockEditorEvent::EditLinkRequested { .. } => cx.emit(NoteEvent::EditLink),
            BlockEditorEvent::LinkClicked { url } => cx.emit(NoteEvent::FollowLink(url.clone())),
            BlockEditorEvent::PasteRequested { request, item } => this.paste(request, item, cx),
            BlockEditorEvent::Copied { markdown } => {
                // Other apps get formatting; the plain text stays Markdown.
                ios::set_pasteboard(markdown, Some(&note_core::paste::markdown_to_html(markdown)));
                LAST_COPY.with(|c| *c.borrow_mut() = Some(markdown.to_string()));
            }
            BlockEditorEvent::CompletionKey(key) => cx.emit(NoteEvent::CompletionKey(*key)),
            BlockEditorEvent::Focus => cx.emit(NoteEvent::Focus),
            BlockEditorEvent::Blur => cx.emit(NoteEvent::Blur),
            _ => {}
        });
        let mut note = Self {
            path,
            base,
            editor,
            scroll,
            source: None,
            mirror: None,
            mirror_leads: false,
            mirror_task: None,
            mirror_subscription: None,
            saved_revision,
            source_dirty: false,
            save_task: None,
            disk_stamp: None,
            _watch: Task::ready(()),
            keyboard: Pixels::ZERO,
            height: Pixels::ZERO,
            chips: Pixels::ZERO,
            _subscriptions: vec![subscription],
        };
        note.disk_stamp = stamp(&note.path);
        note._watch = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(WATCH_INTERVAL).await;
                if this.update(cx, |this, cx| this.check_disk(cx)).is_err() {
                    break;
                }
            }
        });
        note.apply_settings(cx);
        note
    }

    /// Typing, spelling and code options from the settings.
    pub fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let settings = Prefs::settings(cx).clone();
        let typing = markdown_editor::TypingOptions {
            auto_pair: settings.auto_pair,
            smart_punctuation: settings.smart_punctuation,
            quotes: note_core::settings::quote_marks(&settings.quotes, l10n::language()),
            quotes_by_script: settings.quotes == "auto",
            emoji: settings.emoji_shortcodes,
        };
        // The iPhone's own caret: 2 pt in the accent color.
        let caret = markdown_editor::BlockEditorStyle::default().with_caret(cx.theme().primary).with_caret_width(px(2.));
        self.editor.update(cx, |e, cx| {
            e.set_editor_style(caret, cx);
            e.set_typing_options(typing);
            e.set_code_line_numbers(settings.code_line_numbers, cx);
            if e.checks_spelling() != settings.spell_check {
                let checker: Option<markdown_editor::SpellChecker> =
                    settings.spell_check.then(|| std::rc::Rc::new(ios::misspelled) as markdown_editor::SpellChecker);
                e.set_spell_checker(checker, cx);
            }
        });
    }

    pub fn title(&self) -> String {
        self.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }

    pub fn dir(&self) -> Option<PathBuf> {
        self.path.parent().map(Path::to_path_buf)
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |this, cx| this.save_now(cx));
        }));
    }

    /// The text a save writes: the source as typed in source mode, else the
    /// editor's document merged into the file's old spelling.
    pub fn file_text(&self, cx: &App) -> String {
        match &self.source {
            Some(source) => source.read(cx).value().to_string(),
            None => preserve::merge(&self.base, &self.editor.read(cx).source(), &markdown_editor::canonicalize),
        }
    }

    pub fn is_dirty(&self, cx: &App) -> bool {
        self.source_dirty || self.editor.read(cx).revision() != self.saved_revision
    }

    pub fn save_now(&mut self, cx: &mut Context<Self>) {
        self.save_task = None;
        self.apply_mirror(cx);
        if !self.is_dirty(cx) {
            return;
        }
        let mut text = self.file_text(cx);
        // The file changed elsewhere since we read it: keep those edits too.
        if self.source.is_none()
            && let Ok(disk) = std::fs::read_to_string(&self.path)
            && disk != self.base
        {
            text = note_core::merge::merge3(&self.base, &text, &disk);
            self.show_text(&text, cx);
        }
        match fsio::write_atomic(&self.path, text.as_bytes()) {
            Ok(()) => {
                self.saved_revision = self.editor.read(cx).revision();
                self.source_dirty = false;
                self.base = text;
                self.disk_stamp = stamp(&self.path);
            }
            Err(e) => eprintln!("washi: cannot save {}: {e}", self.path.display()),
        }
    }

    /// Look at the file: when it changed elsewhere, show the change. Edits
    /// not yet saved here are merged with it. iCloud files are asked to
    /// download their newest version first.
    fn check_disk(&mut self, cx: &mut Context<Self>) {
        if crate::sync::icloud_dir(cx).is_some_and(|dir| self.path.starts_with(dir)) {
            ios::start_downloading(&self.path);
        }
        let now = stamp(&self.path);
        if now.is_none() || now == self.disk_stamp {
            return;
        }
        self.disk_stamp = now;
        self.follow_disk(cx);
    }

    /// The file changed under us (a sync pulled it, another device saved
    /// it): read it again, merged with edits of our own.
    pub fn reload_if_clean(&mut self, cx: &mut Context<Self>) {
        self.disk_stamp = stamp(&self.path);
        self.follow_disk(cx);
    }

    fn follow_disk(&mut self, cx: &mut Context<Self>) {
        if self.source.is_some() {
            return;
        }
        let Ok(disk) = std::fs::read_to_string(&self.path) else { return };
        if disk == self.base {
            return;
        }
        if self.is_dirty(cx) {
            let merged = note_core::merge::merge3(&self.base, &self.file_text(cx), &disk);
            self.show_text(&merged, cx);
            self.save_task = None;
            if fsio::write_atomic(&self.path, merged.as_bytes()).is_ok() {
                self.disk_stamp = stamp(&self.path);
            }
            self.saved_revision = self.editor.read(cx).revision();
            self.base = merged;
        } else {
            self.show_text(&disk, cx);
            self.saved_revision = self.editor.read(cx).revision();
            self.base = disk;
        }
        cx.emit(NoteEvent::Edited);
        cx.notify();
    }

    /// Put `text` in the editor, the caret staying in the same paragraph.
    fn show_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let spot = {
            let editor = self.editor.read(cx);
            editor.model().caret().and_then(|caret| {
                let ix = editor.model().document().leaves().position(|leaf| leaf.id() == caret.block)?;
                Some((ix, caret.offset))
            })
        };
        let changed = self.editor.update(cx, |e, cx| {
            if e.source() == text {
                return false;
            }
            let _ = e.set_source(text, cx);
            true
        });
        if changed && let Some((leaf, offset)) = spot {
            self.place_caret(leaf, offset, false, cx);
        }
    }

    /// Move to another name in the same folder.
    pub fn rename(&mut self, path: PathBuf, cx: &mut Context<Self>) -> std::io::Result<()> {
        self.save_now(cx);
        std::fs::rename(&self.path, &path)?;
        self.path = path;
        cx.notify();
        Ok(())
    }

    // ---- source mode ----------------------------------------------------

    pub fn is_source(&self) -> bool {
        self.source.is_some()
    }

    /// Switch between the page and its Markdown. The source shows the text
    /// as it would be saved; leaving it loads the edited text back.
    pub fn toggle_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.source.take() {
            None => {
                let text = self.file_text(cx);
                let state = cx.new(|cx| {
                    let mut state = EditorState::new(window, cx).language("markdown").line_number(false).soft_wrap(true);
                    state.set_value(text, window, cx);
                    state
                });
                let sub = cx.subscribe(&state, |this, _, event: &InputEvent, cx| {
                    if let InputEvent::Change = event {
                        this.source_dirty = true;
                        this.schedule_save(cx);
                        cx.emit(NoteEvent::Edited);
                    }
                });
                self._subscriptions.push(sub);
                self.source = Some(state);
            }
            Some(source) => {
                let text = source.read(cx).value().to_string();
                if self.source_dirty {
                    self.save_now(cx);
                }
                self.editor.update(cx, |e, cx| {
                    let _ = e.set_source(&text, cx);
                });
                self.saved_revision = self.editor.read(cx).revision();
                self.base = text;
            }
        }
        cx.notify();
    }

    // ---- the Markdown beside the page (split view) -------------------------

    /// Show the note's Markdown beside the page; edits on either side reach
    /// the other. Source mode is left first: the page shows beside it.
    pub fn open_mirror(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.source.is_some() {
            self.toggle_source(window, cx);
        }
        let text = self.file_text(cx);
        let state = cx.new(|cx| {
            let mut state = EditorState::new(window, cx).language("markdown").line_number(false).soft_wrap(true);
            state.set_value(text, window, cx);
            state
        });
        self.mirror_subscription = Some(cx.subscribe_in(&state, window, |this, state, event: &InputEvent, window, cx| {
            // Typed here, not filled in from the page.
            if let InputEvent::Change = event
                && state.read(cx).focus_handle(cx).is_focused(window)
            {
                this.mirror_leads = true;
                this.mirror_task = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(MIRROR_DELAY).await;
                    let _ = this.update(cx, |this, cx| this.apply_mirror(cx));
                }));
            }
        }));
        self.mirror = Some(state);
        cx.notify();
    }

    pub fn close_mirror(&mut self, cx: &mut Context<Self>) {
        self.apply_mirror(cx);
        self.mirror = None;
        self.mirror_task = None;
        self.mirror_subscription = None;
        cx.notify();
    }

    /// The Markdown typed beside the page, into the page.
    fn apply_mirror(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.mirror_leads) {
            return;
        }
        let Some(mirror) = self.mirror.clone() else { return };
        let text = mirror.read(cx).value().to_string();
        self.show_text(&text, cx);
        if self.save_task.is_none() {
            self.schedule_save(cx);
        }
        cx.emit(NoteEvent::Edited);
        cx.notify();
    }

    /// The page changed: the Markdown beside it follows, unless it is being
    /// typed in.
    pub fn refresh_mirror(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mirror) = self.mirror.clone() else { return };
        if self.mirror_leads || mirror.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        self.mirror_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(MIRROR_DELAY).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.mirror_leads {
                    return;
                }
                let text = this.file_text(cx);
                mirror.update(cx, |mirror, cx| {
                    if mirror.value() != text.as_str() {
                        mirror.set_value(text, window, cx);
                    }
                });
            });
        }));
    }

    // ---- clipboard -------------------------------------------------------

    fn paste(&mut self, request: &PasteRequest, item: &ClipboardItem, cx: &mut Context<Self>) {
        let editor = self.editor.clone();
        let text = item.text().filter(|t| !t.is_empty());
        let own = LAST_COPY.with(|c| c.borrow().clone()).is_some_and(|own| Some(&own) == text.as_ref());
        if own || BlockEditorState::is_plain_paste(request) {
            editor.update(cx, |s, cx| s.apply_paste(request, text.as_deref(), cx));
            return;
        }
        if text.is_none()
            && let Some(markdown) = self.paste_picture()
        {
            editor.update(cx, |s, cx| s.apply_paste_markdown(request, &markdown, cx));
            return;
        }
        // Cells from a spreadsheet arrive as tab-separated rows: a table.
        let in_code = matches!(editor.read(cx).block_kind_at_caret(), Some(BlockKind::CodeBlock));
        if let Some(table) = text.as_deref().filter(|_| !in_code).and_then(note_core::paste::tsv_to_table) {
            editor.update(cx, |s, cx| s.apply_paste_markdown(request, &table, cx));
            return;
        }
        let markdown = (!in_code)
            .then(ios::pasteboard_html)
            .flatten()
            .map(|html| note_core::paste::html_to_markdown(&html))
            .filter(|md| !md.trim().is_empty());
        editor.update(cx, |s, cx| match markdown {
            Some(markdown) => s.apply_paste_markdown(request, &markdown, cx),
            None => s.apply_paste(request, text.as_deref(), cx),
        });
    }

    /// The pasteboard's picture saved into `assets/`; its Markdown.
    fn paste_picture(&self) -> Option<String> {
        let (bytes, ext) = ios::pasteboard_picture()?;
        let dir = self.dir()?.join("assets");
        let file = washi_shared::markup::save_picture(&dir, &bytes, ext).ok()?;
        let name = file.file_name()?.to_string_lossy().into_owned();
        Some(washi_shared::markup::image_markdown(&format!("assets/{name}"), "", None))
    }

    /// Insert Markdown at the caret (a picture, a link).
    pub fn insert_markdown(&mut self, markdown: &str, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| {
            if let Ok(capture) = state.capture_selection() {
                let _ = state.replace_captured_markdown(&capture, markdown, cx);
            }
        });
    }

    // ---- navigation --------------------------------------------------------

    /// Headings: (leaf index, level, text).
    pub fn headings(&self, cx: &App) -> Vec<(usize, u8, String)> {
        self.editor
            .read(cx)
            .model()
            .document()
            .leaves()
            .enumerate()
            .filter_map(|(ix, leaf)| match leaf.kind() {
                BlockKind::Heading { level } => {
                    Some((ix, level, leaf.text().unwrap_or_default().replace('\u{FFFC}', "").trim().to_string()))
                }
                _ => None,
            })
            .collect()
    }

    /// Put the caret at the start of leaf `leaf` and scroll to it.
    pub fn go_to_leaf(&mut self, leaf: usize, offset: usize, cx: &mut Context<Self>) {
        self.place_caret(leaf, offset, true, cx);
    }

    fn place_caret(&mut self, leaf: usize, offset: usize, reveal: bool, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| {
            let target = state.model().document().leaves().nth(leaf).map(|leaf| {
                let text = leaf.text().unwrap_or_default();
                let mut offset = offset.min(text.len());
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

    /// Put the caret on the heading `#anchor` names; whether there is one.
    pub fn go_to_heading(&mut self, anchor: &str, cx: &mut Context<Self>) -> bool {
        let found = self.headings(cx).into_iter().find(|(_, _, text)| note_core::links::is_heading(anchor, text));
        match found {
            Some((leaf, _, _)) => {
                self.go_to_leaf(leaf, 0, cx);
                true
            }
            None => false,
        }
    }

    /// Put the caret in the note (its source, in source mode).
    pub fn focus(note: &Entity<Note>, window: &mut Window, cx: &mut App) {
        let (source, editor) = {
            let n = note.read(cx);
            (n.source.clone(), n.editor.clone())
        };
        match source {
            Some(source) => source.update(cx, |source, cx| source.focus(window, cx)),
            None => editor.update(cx, |state, cx| state.focus(window, cx)),
        }
        // iOS shows the keyboard for a focused field; Android waits to be asked.
        #[cfg(target_os = "android")]
        window.request_virtual_keyboard();
    }

    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        match &self.source {
            Some(source) => source.read(cx).focus_handle(cx).contains_focused(window, cx),
            None => self.editor.read(cx).focus_handle(cx).contains_focused(window, cx),
        }
    }

    /// Words, characters and reading time of the note.
    pub fn stats(&self, cx: &App) -> note_core::stats::TextStats {
        note_core::stats::TextStats::of_markdown(&self.file_text(cx))
    }
}

/// The bar at the bottom: format buttons while editing, stats otherwise.
pub(crate) const BAR_HEIGHT: Pixels = px(48.);

impl Render for Note {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let insets = window.insets();
        let settings = Prefs::settings(cx).clone();
        let focused = self.editor.read(cx).focus_handle(cx).is_focused(window);
        let height = window.viewport_size().height;
        if (insets.ime.bottom > self.keyboard || height < self.height) && focused {
            let editor = self.editor.clone();
            window.defer(cx, move |_, cx| editor.update(cx, |state, cx| state.reveal_caret(cx)));
        }
        self.keyboard = insets.ime.bottom;
        self.height = height;
        // The format bar and the keyboard cover the bottom of the screen:
        // leave that much room so the caret can be scrolled above them.
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom) + px(96.);
        // The scroll area ends at the bar, so the editor keeps the caret
        // above the bar and the keyboard rather than behind them.
        let chips = if focused { self.chips } else { Pixels::ZERO };
        let covered = insets.ime.bottom.max(insets.safe_area.bottom) + BAR_HEIGHT + chips;
        let text_size = px(settings.font_size);
        if let Some(source) = &self.source {
            return div()
                .id("note-source")
                .flex_1()
                .min_h_0()
                .px(px(12.))
                .pt(px(8.))
                .pb(bottom - px(72.))
                .child(Editor::new(source).h_full().bordered(false).text_size(text_size * 0.9))
                .into_any_element();
        }
        let mut editor = BlockEditor::new(&self.editor)
            .image_source(washi_shared::images::resolver(self.dir()))
            .w_full()
            .min_h_full()
            .px(px(20.))
            .pt(px(12.))
            // Also the margin the caret keeps from the bar when revealed.
            .pb(px(28.))
            .text_size(text_size);
        if let Some(family) = &settings.font_family {
            editor = editor.font_family(SharedString::from(family.clone()));
        }
        let theme = cx.theme();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(theme.background)
            .pb(covered)
            .child(
                div()
                    .id("note")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    // A readable line on a tablet; a phone is narrower anyway.
                    // Each paragraph lines up by its own direction, not the interface's.
                    .child(div().w_full().flex().justify_center().text_left().child(div().w_full().max_w(px(820.)).child(editor))),
            )
            .into_any_element()
    }
}
