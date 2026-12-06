//! The window: tabs of documents, a sidebar (folder tree, outline) and hot
//! exit. Nothing is ever lost on quit or crash: unsaved text is written to
//! the session store at most ~300 ms after it was typed.

use washi_shared::direction::Mirror as _;
use crate::forward_chevron;
use l10n::{t, tf};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use markdown_editor::BlockEditor;
use note_core::session::{Beside as BesideRecord, Session, SessionStore, UiState, WindowRect};
use note_core::stats::TextStats;

use crate::actions::*;
use crate::document::{Conflict, Document, DocumentEvent};
use crate::filetree::FileTree;
use crate::find::{FindBar, FindEvent};
use crate::folder_search::{FolderSearch, FolderSearchEvent};
use crate::git_panel::GitPanelEvent;
use crate::quick_open::{QuickOpen as QuickOpenPalette, QuickOpenEvent};
use crate::sync_setup::{SetupEvent, SetupKind, SyncSetup};
use crate::presenter::snippets::Layout;
use crate::tip::tip;
use crate::watch::Watcher;
use crate::windows::{FlushJob, Persist, Windows};

const FLUSH_DELAY: Duration = Duration::from_millis(300);
/// Height of the window's top bar (traffic lights, tabs, buttons).
const TITLE_BAR_HEIGHT: Pixels = px(40.);
/// Room the traffic lights take at the left of the top bar.
const TRAFFIC_LIGHTS_WIDTH: Pixels = px(84.);
/// Panel width limits when dragging their edges, and the widths a double
/// click on an edge restores.
const SIDEBAR_MIN: f32 = 160.;
const SIDEBAR_MAX: f32 = 560.;
const SIDEBAR_DEFAULT: f32 = 240.;
const ASSISTANT_MIN: f32 = 280.;
const ASSISTANT_MAX: f32 = 720.;
const ASSISTANT_DEFAULT: f32 = 340.;
/// The document keeps at least this much room next to the sidebar.
const SHEET_MIN: f32 = 320.;
/// Typing pauses this long before the word count updates.
const STATS_DELAY: Duration = Duration::from_millis(250);

/// A right-clicked misspelled word and what to offer for it.
/// A misspelled word the page menu offers to fix.
#[derive(Clone)]
struct Misspelling {
    doc: WeakEntity<Document>,
    block: markdown_editor::BlockId,
    range: std::ops::Range<usize>,
    word: String,
}

/// The page's right-click menu, while it shows.
struct PageMenu {
    menu: Entity<PopupMenu>,
    at: Point<Pixels>,
    _dismissed: Subscription,
}

/// The panel whose edge is being dragged.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Sidebar,
    Assistant,
    /// The line between the panes of a split window.
    Split,
}

/// What a split window shows beside the active tab.
enum Beside {
    /// The window's other tabs, to choose one.
    Pick,
    /// Another tab, an editor too: a click in it makes it the active tab.
    /// `active_start`: the active tab is in the start pane.
    Tab { other: Entity<Document>, active_start: bool },
    /// The active tab's Markdown, editable (the document's mirror).
    Markdown,
    /// The active tab's PDF pages.
    Preview(Entity<crate::preview::Preview>),
}

/// The share of a split window a pane keeps at least.
const SPLIT_MIN: f32 = 0.2;
/// Pixels a pane keeps at least.
const PANE_MIN: f32 = 260.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SidebarTab {
    Files,
    Outline,
    Search,
}

pub struct Workspace {
    persist: Arc<Persist>,
    docs: Vec<Entity<Document>>,
    active: usize,
    ui: UiState,
    tree: Option<FileTree>,
    watcher: Watcher,
    /// Tabs closed since the last flush whose buffers can go.
    closed: Vec<String>,
    flush_seq: u64,
    flush_timer: Option<Task<()>>,
    flush_chain: Option<Task<()>>,
    status: SharedString,
    /// The link under the mouse, shown in the status bar.
    hovered_link: Option<String>,
    /// A press on the top bar's empty space: moving now drags the window.
    drag_window: bool,
    /// A panel's inner edge is being dragged.
    resizing: Option<Panel>,
    /// Counts for the status bar: (document id, revision, counts).
    stats: Option<(String, u64, TextStats)>,
    stats_pending: Option<(String, u64)>,
    stats_task: Option<Task<()>>,
    assistant: Entity<crate::assistant::Assistant>,
    git: Entity<crate::git_panel::GitPanel>,
    /// The find bar over the document (⌘F).
    find: Option<Entity<FindBar>>,
    /// The sidebar's Search tab (⇧⌘F).
    folder_search: Entity<FolderSearch>,
    /// Quick Open (⌘P), while it shows.
    quick_open: Option<Entity<QuickOpenPalette>>,
    /// Setting git sync up, while it shows.
    sync_setup: Option<Entity<crate::sync_setup::SyncSetup>>,
    /// The completion list at the caret (`[[` notes, `:` emoji).
    completion: Option<washi_shared::complete::Completion>,
    /// The open folder's notes, for `[[` completion: (root, notes).
    notes_cache: Option<(PathBuf, Vec<PathBuf>)>,
    /// The page's right-click menu.
    page_menu: Option<PageMenu>,
    /// The code block language list, while it shows.
    lang_picker: Option<Entity<washi_shared::code_lang::LangPicker>>,
    /// The superscript / subscript settings the open documents were read with.
    scripts: (bool, bool),
    /// Split view: what shows beside the active tab.
    beside: Option<Beside>,
    /// Quick Open was opened to choose what goes beside the active tab.
    quick_open_beside: bool,
    /// The window is closing once its unsaved tabs are dealt with.
    closing: bool,
    /// The window closed (not the app): nothing more to write.
    gone: bool,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    /// A window with `session`'s tabs and looks, then `open_paths` opened
    /// in it; `status` shows in its status bar.
    pub fn new(
        session: Session,
        open_paths: Vec<PathBuf>,
        status: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (watcher, mut changes) = Watcher::new();
        let mut subscriptions = Vec::new();
        Windows::register(cx.entity().downgrade(), window.window_handle(), session.clone(), cx);
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                Windows::set_front(cx.entity_id(), cx);
                // Pick up keymap.json edited in another app.
                crate::keys::Keymap::reload_if_changed(cx);
                this.git.update(cx, |git, cx| git.activated(cx));
                crate::default_app::refresh(cx);
            } else {
                this.flush(cx);
            }
        }));
        subscriptions.push(cx.observe_window_appearance(window, |_, window, cx| {
            let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
            crate::appearance::apply(Some(dark), cx);
        }));

        // Closing the last window is quitting: hot exit, no questions.
        // Another one asks about its unsaved tabs first.
        let handle = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            handle.upgrade().is_none_or(|this| this.update(cx, |this, cx| this.request_close(window, cx)))
        });
        subscriptions.push(cx.on_app_quit(|this, cx| {
            this.flush_blocking(cx);
            async {}
        }));

        let weak = cx.entity().downgrade();
        let assistant = cx.new(|cx| crate::assistant::Assistant::new(weak, window, cx));
        let git = cx.new(|cx| crate::git_panel::GitPanel::new(window, cx));
        // The status bar shows how syncing went.
        subscriptions.push(cx.observe(&git, |_, _, cx| cx.notify()));
        subscriptions.push(cx.subscribe_in(&git, window, |this, _, event: &GitPanelEvent, window, cx| match event {
            GitPanelEvent::Setup(kind) => this.open_sync_setup(kind.clone(), window, cx),
            GitPanelEvent::OpenConflict { file, copy } => {
                this.open_path(file.clone(), window, cx);
                this.open_path_beside(copy.clone(), window, cx);
            }
        }));
        let folder_search = cx.new(|cx| FolderSearch::new(window, cx));
        // Open notes with unsaved edits are searched as they are now.
        let weak = cx.entity().downgrade();
        folder_search.update(cx, |s, _| {
            s.set_open_texts(move |cx| {
                weak.upgrade()
                    .map(|ws| {
                        ws.read(cx)
                            .docs
                            .iter()
                            .filter(|d| d.read(cx).is_dirty())
                            .filter_map(|d| Some((d.read(cx).path.clone()?, d.read(cx).source(cx))))
                            .collect()
                    })
                    .unwrap_or_default()
            })
        });
        subscriptions.push(cx.subscribe_in(&folder_search, window, |this, _, event: &FolderSearchEvent, window, cx| {
            let FolderSearchEvent::Open { path, query, case_sensitive, range } = event;
            this.open_search_result(path.clone(), query.clone(), *case_sensitive, range.clone(), window, cx);
        }));
        let mut this = Self {
            persist: Windows::persist(cx),
            docs: Vec::new(),
            active: 0,
            ui: session.ui.clone(),
            tree: session.ui.sidebar_root.clone().filter(|p| p.is_dir()).map(FileTree::new),
            watcher,
            closed: Vec::new(),
            flush_seq: 0,
            flush_timer: None,
            flush_chain: None,
            status: SharedString::default(),
            hovered_link: None,
            drag_window: false,
            resizing: None,
            stats: None,
            stats_pending: None,
            stats_task: None,
            assistant,
            git,
            find: None,
            folder_search,
            quick_open: None,
            sync_setup: None,
            completion: None,
            notes_cache: None,
            page_menu: None,
            lang_picker: None,
            scripts: {
                let s = crate::appearance::AppSettings::get(cx);
                (s.superscript, s.subscript)
            },
            beside: None,
            quick_open_beside: false,
            closing: false,
            gone: false,
            _subscriptions: subscriptions,
        };

        let mut missing = Vec::new();
        for record in &session.tabs {
            let stored = this.persist.store.restore(&record.id);
            match this.new_document(window, cx, |window, cx| Document::restore(record, stored, window, cx)) {
                Ok(doc) => this.docs.push(doc),
                Err(e) => missing.push(e),
            }
        }
        this.active = session.active.min(this.docs.len().saturating_sub(1));
        this.restore_beside(session.ui.beside.as_ref(), window, cx);

        this.open_paths(open_paths, window, cx);
        if this.docs.is_empty() {
            this.new_tab(window, cx);
        }
        if let Some(status) = status {
            this.status = status.into();
        } else if !missing.is_empty() {
            this.status = tf("status.missing", &[("list", &missing.join(", "))]).into();
        }

        let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
        crate::appearance::apply(Some(dark), cx);
        crate::appearance::set_zoom(this.ui.zoom, cx);
        // Zoom is app-wide (⌘+ works from any window); keep it in the session.
        this._subscriptions.push(cx.observe_global::<crate::appearance::Zoom>(|this, cx| {
            this.ui.zoom = crate::appearance::zoom(cx);
            this.schedule_flush(cx);
            cx.notify();
        }));

        cx.spawn_in(window, async move |this, cx| {
            while let Some(first) = changes.next().await {
                let mut paths = vec![first];
                // Let a burst of events settle, then take them all.
                cx.background_executor().timer(Duration::from_millis(100)).await;
                while let Ok(path) = changes.try_recv() {
                    paths.push(path);
                }
                if this
                    .update_in(cx, |this, window, cx| this.on_fs_changes(paths, window, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        this.update_watches(cx);
        let root = this.tree.as_ref().map(|t| t.root.clone());
        this.git.update(cx, |git, cx| git.set_root(root.clone(), cx));
        this.folder_search.update(cx, |s, cx| s.set_root(root, cx));
        this.focus_active(window, cx);
        this.flush(cx);
        this
    }

    fn new_document(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        build: impl FnOnce(&mut Window, &mut Context<Document>) -> Result<Document, String>,
    ) -> Result<Entity<Document>, String> {
        let mut error = None;
        let mut build = Some(build);
        let entity = cx.new(|cx| match (build.take().unwrap())(window, cx) {
            Ok(doc) => doc,
            Err(e) => {
                error = Some(e);
                Document::untitled(String::new(), window, cx)
            }
        });
        if let Some(e) = error {
            return Err(e);
        }
        let sub = cx.subscribe_in(&entity, window, |this, doc, event: &DocumentEvent, window, cx| {
            match event {
                DocumentEvent::Edited => {
                    this.schedule_flush(cx);
                    if this.active_doc() == Some(doc) {
                        this.update_completion(true, cx);
                    }
                }
                DocumentEvent::StateChanged => {
                    this.update_watches(cx);
                    this.schedule_flush(cx);
                }
                DocumentEvent::CompletionKey(key) => {
                    if let Some(completion) = this.completion.as_mut() {
                        match key {
                            markdown_editor::CompletionKey::Up => completion.move_selection(-1),
                            markdown_editor::CompletionKey::Down => completion.move_selection(1),
                            markdown_editor::CompletionKey::Accept => {
                                let ix = completion.selected;
                                this.accept_completion(ix, window, cx);
                            }
                        }
                        cx.notify();
                    }
                    return;
                }
                DocumentEvent::ContextMenu(at, misspelled) => {
                    this.open_page_menu(doc.clone(), *at, misspelled.clone(), window, cx);
                    return;
                }
                DocumentEvent::LinkClicked(url) => {
                    this.follow_link(doc.clone(), url, window, cx);
                    return;
                }
                DocumentEvent::LinkHovered(url) => {
                    // A wiki link reads as written.
                    let url = url.as_ref().map(|u| match u.strip_prefix("wiki:") {
                        Some(inner) => format!("[[{inner}]]"),
                        None => u.to_string(),
                    });
                    if this.hovered_link != url {
                        this.hovered_link = url;
                        cx.notify();
                    }
                    return;
                }
                DocumentEvent::CaretMoved => {
                    if this.completion.is_some() {
                        this.update_completion(false, cx);
                    }
                    if this.ui.typewriter && this.active_doc() == Some(doc) {
                        // The caret's new place is known after the next layout.
                        let doc = doc.downgrade();
                        window.on_next_frame(move |_, cx| {
                            if let Some(doc) = doc.upgrade() {
                                doc.read(cx).center_caret(cx);
                            }
                        });
                    }
                    return;
                }
            }
            cx.notify();
        });
        self._subscriptions.push(sub);
        cx.observe(&entity, |_, _, cx| cx.notify()).detach();
        Ok(entity)
    }

    /// The active document for the assistant: its text and selection.
    pub fn assistant_context(&self, cx: &App) -> Option<crate::assistant::DocContext> {
        let doc = self.active_doc()?.clone();
        let (source, source_mode, selection) = {
            let d = doc.read(cx);
            let editor = d.editor.read(cx);
            let selection = if d.is_source_mode() {
                None
            } else {
                editor.selected_markdown().zip(editor.capture_selection().ok())
            };
            (d.source(cx), d.is_source_mode(), selection)
        };
        Some(crate::assistant::DocContext { doc, source, selection, source_mode })
    }

    fn on_toggle_assistant(&mut self, _: &ToggleAssistant, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.assistant_visible = !self.ui.assistant_visible;
        if self.ui.assistant_visible {
            let input = self.assistant.read(cx).input();
            input.update(cx, |input, cx| input.focus(window, cx));
        } else {
            self.focus_active(window, cx);
        }
        self.schedule_flush(cx);
        cx.notify();
    }

    fn active_doc(&self) -> Option<&Entity<Document>> {
        self.docs.get(self.active)
    }

    fn focus_active(&self, window: &mut Window, cx: &mut App) {
        if let Some(doc) = self.active_doc() {
            Document::focus(doc, window, cx);
        }
    }

    // ---- hot exit ---------------------------------------------------------

    /// This window's part of the session.
    fn session(&self, cx: &App) -> Session {
        let mut ui = self.ui.clone();
        ui.beside = match &self.beside {
            Some(Beside::Tab { other, active_start }) => {
                Some(BesideRecord::Tab { id: other.read(cx).id.clone(), active_start: *active_start })
            }
            Some(Beside::Markdown) => Some(BesideRecord::Markdown),
            Some(Beside::Preview(_)) => Some(BesideRecord::Preview),
            Some(Beside::Pick) | None => None,
        };
        Session {
            tabs: self.docs.iter().map(|d| d.read(cx).record(cx)).collect(),
            active: self.active,
            ui,
            ..Default::default()
        }
    }

    /// How this window looks (for a new one opened from it).
    pub fn window_ui(&self) -> UiState {
        self.ui.clone()
    }

    /// Flush soon. Called on every edit; a flush already scheduled covers
    /// later edits too, so continuous typing still flushes every 300 ms.
    fn schedule_flush(&mut self, cx: &mut Context<Self>) {
        if self.flush_timer.is_some() {
            return;
        }
        self.flush_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLUSH_DELAY).await;
            let _ = this.update(cx, |this, cx| {
                this.flush_timer = None;
                this.flush(cx);
            });
        }));
    }

    /// Recount the active document when it changed: at once after a tab
    /// switch, after a pause while typing. Counting runs in the background.
    fn refresh_stats(&mut self, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        let key = {
            let doc = doc.read(cx);
            if doc.text_only.is_some() {
                return;
            }
            (doc.id.clone(), doc.revision())
        };
        let counted = self.stats.as_ref().is_some_and(|(id, rev, _)| *id == key.0 && *rev == key.1);
        if counted || self.stats_pending.as_ref() == Some(&key) {
            return;
        }
        let typing = self.stats.as_ref().is_some_and(|(id, _, _)| *id == key.0);
        self.stats_pending = Some(key);
        self.stats_task = Some(cx.spawn(async move |this, cx| {
            if typing {
                cx.background_executor().timer(STATS_DELAY).await;
            }
            let Ok((key, text)) = this.update(cx, |_, cx| {
                let doc = doc.read(cx);
                ((doc.id.clone(), doc.revision()), doc.source(cx))
            }) else {
                return;
            };
            let stats = cx.background_spawn(async move { TextStats::of_markdown(&text) }).await;
            let _ = this.update(cx, |this, cx| {
                this.stats = Some((key.0, key.1, stats));
                this.stats_pending = None;
                cx.notify();
            });
        }));
    }

    /// The counts for the status bar, or `None` (empty or not Markdown).
    fn stats_label(&self, cx: &App) -> Option<String> {
        let doc = self.active_doc()?.read(cx);
        if doc.text_only.is_some() {
            return None;
        }
        let (_, _, stats) = self.stats.as_ref().filter(|(id, _, _)| *id == doc.id)?;
        if stats.words == 0 {
            return None;
        }
        Some(
            [
                tf("stats.words", &[("count", &stats.words)]),
                tf("stats.chars", &[("count", &stats.chars)]),
                tf("stats.sentences", &[("count", &stats.sentences)]),
                tf("stats.reading", &[("count", &stats.reading_minutes())]),
            ]
            .join("  ·  "),
        )
    }

    /// Follow the pointer while a panel's edge is dragged, keeping room for
    /// the document between the panels.
    fn resize_panel(&mut self, panel: Panel, x: Pixels, window: &Window, cx: &mut Context<Self>) {
        let window_width = f32::from(window.viewport_size().width);
        // Right to left, the sidebar is on the right: measure from there.
        let x = if washi_shared::direction::rtl() { window_width - f32::from(x) } else { f32::from(x) };
        if panel == Panel::Split {
            return self.resize_split(x, window, cx);
        }
        let sidebar = if self.ui.sidebar_visible { self.ui.sidebar_width } else { 0. };
        let assistant = if self.ui.assistant_visible { self.ui.assistant_width } else { 0. };
        let (width, current) = match panel {
            Panel::Sidebar => {
                let room = window_width - assistant - SHEET_MIN;
                (x.min(room).clamp(SIDEBAR_MIN, SIDEBAR_MAX), &mut self.ui.sidebar_width)
            }
            Panel::Assistant => {
                let room = window_width - sidebar - SHEET_MIN;
                ((window_width - x).min(room).clamp(ASSISTANT_MIN, ASSISTANT_MAX), &mut self.ui.assistant_width)
            }
            Panel::Split => return,
        };
        if (width - *current).abs() >= 0.5 {
            *current = width.round();
            cx.notify();
        }
    }

    /// The panels' widths as drawn: the saved widths, scaled down together
    /// when the window is too narrow to leave the document its room.
    fn panel_widths(&self, window_width: f32, zen: bool) -> (f32, f32) {
        let sidebar = if self.ui.sidebar_visible && !zen { self.ui.sidebar_width } else { 0. };
        let assistant = if self.ui.assistant_visible && !zen { self.ui.assistant_width } else { 0. };
        let room = (window_width - SHEET_MIN).max(0.);
        if sidebar + assistant <= room {
            return (sidebar, assistant);
        }
        let scale = room / (sidebar + assistant);
        (sidebar * scale, assistant * scale)
    }

    fn end_resize(&mut self, cx: &mut Context<Self>) {
        if self.resizing.take().is_some() {
            self.schedule_flush(cx);
            cx.notify();
        }
    }

    /// A strip on a panel's inner edge: drag to resize, double click to
    /// restore the default width.
    fn resize_handle(&self, panel: Panel, cx: &mut Context<Self>) -> Stateful<Div> {
        let (id, default) = match panel {
            Panel::Sidebar => ("sidebar-resize", SIDEBAR_DEFAULT),
            Panel::Assistant => ("assistant-resize", ASSISTANT_DEFAULT),
            Panel::Split => ("split-resize", 0.5),
        };
        div()
            .id(id)
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(5.))
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.resizing = Some(panel);
                    cx.stop_propagation();
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.click_count() >= 2 {
                    match panel {
                        Panel::Sidebar => this.ui.sidebar_width = default,
                        Panel::Assistant => this.ui.assistant_width = default,
                        Panel::Split => this.ui.split = default,
                    }
                    this.schedule_flush(cx);
                    cx.notify();
                }
            }))
    }

    fn build_job(&mut self, cx: &mut Context<Self>) -> FlushJob {
        self.flush_seq += 1;
        let record = self.session(cx);
        let (seq, session) = Windows::session(cx.entity_id(), record, cx);
        let mut job = FlushJob {
            seq,
            window: cx.entity_id().as_u64(),
            window_seq: self.flush_seq,
            buffers: Vec::new(),
            bases: Vec::new(),
            session,
            remove: std::mem::take(&mut self.closed),
        };
        for doc in &self.docs {
            doc.update(cx, |doc, cx| {
                if doc.is_dirty() {
                    if doc.persisted_revision != Some(doc.revision()) {
                        job.buffers.push((doc.id.clone(), doc.source(cx)));
                        doc.persisted_revision = Some(doc.revision());
                    }
                    if doc.path.is_some() && !doc.base_persisted {
                        job.bases.push((doc.id.clone(), doc.base.clone()));
                        doc.base_persisted = true;
                    }
                } else if doc.persisted_revision.is_some() || doc.base_persisted {
                    job.remove.push(doc.id.clone());
                    doc.persisted_revision = None;
                    doc.base_persisted = false;
                }
            });
        }
        job
    }

    /// Write the session in the background, after any write in flight.
    fn flush(&mut self, cx: &mut Context<Self>) {
        if self.gone {
            return;
        }
        let job = self.build_job(cx);
        let persist = self.persist.clone();
        let previous = self.flush_chain.take();
        self.flush_chain = Some(cx.spawn(async move |this, cx| {
            if let Some(previous) = previous {
                previous.await;
            }
            let result = cx
                .background_spawn(async move { job.run(&persist) })
                .await;
            if let Err(e) = result {
                let _ = this.update(cx, |this, cx| {
                    this.status = tf("status.session_save_failed", &[("error", &e)]).into();
                    cx.notify();
                });
            }
        }));
    }

    /// Write the session now, on this thread (quit, window close).
    fn flush_blocking(&mut self, cx: &mut Context<Self>) {
        self.flush_timer = None;
        if self.gone {
            return;
        }
        let job = self.build_job(cx);
        if let Err(e) = job.run(&self.persist) {
            eprintln!("washi: session flush failed: {e}");
        }
    }

    // ---- split view -------------------------------------------------------

    /// What the session says was beside the active tab.
    fn restore_beside(&mut self, record: Option<&BesideRecord>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(record) = record else { return };
        let Some(doc) = self.active_doc().cloned() else { return };
        self.beside = match record {
            BesideRecord::Tab { id, active_start } => self
                .docs
                .iter()
                .find(|d| d.read(cx).id == *id && **d != doc)
                .map(|other| Beside::Tab { other: other.clone(), active_start: *active_start }),
            BesideRecord::Markdown if doc.read(cx).text_only.is_none() => {
                doc.update(cx, |doc, cx| doc.open_mirror(window, cx));
                Some(Beside::Markdown)
            }
            BesideRecord::Markdown => None,
            BesideRecord::Preview => Some(Beside::Preview(cx.new(|cx| crate::preview::Preview::new(doc, window, cx)))),
        };
    }

    /// Open another tab, the Markdown or the PDF pages beside the active tab.
    fn open_beside(&mut self, kind: BesideKind, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        self.close_beside(window, cx);
        self.beside = match kind {
            // With one other tab there is nothing to choose.
            BesideKind::Tab => match self.docs.iter().filter(|d| **d != doc).collect::<Vec<_>>().as_slice() {
                [other] => Some(Beside::Tab { other: (*other).clone(), active_start: true }),
                _ => Some(Beside::Pick),
            },
            BesideKind::Markdown => {
                if doc.read(cx).text_only.is_some() {
                    self.status = t("status.text_only").into();
                    None
                } else {
                    doc.update(cx, |doc, cx| doc.open_mirror(window, cx));
                    Some(Beside::Markdown)
                }
            }
            BesideKind::Preview => Some(Beside::Preview(cx.new(|cx| crate::preview::Preview::new(doc, window, cx)))),
        };
        self.schedule_flush(cx);
        cx.notify();
    }

    /// Tab `ix` beside the active one.
    fn show_beside(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(other) = self.docs.get(ix).cloned() else { return };
        if ix == self.active {
            return;
        }
        self.close_beside(window, cx);
        self.beside = Some(Beside::Tab { other, active_start: true });
        self.schedule_flush(cx);
        cx.notify();
    }

    /// A file chosen in Quick Open goes beside the active tab.
    fn open_path_beside(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.active_doc().cloned() else { return };
        self.open_paths(vec![path], window, cx);
        let Some(opened) = self.active_doc().cloned() else { return };
        if opened == current {
            return;
        }
        if let Some(ix) = self.docs.iter().position(|d| *d == current) {
            self.active = ix;
        }
        self.beside = Some(Beside::Tab { other: opened, active_start: true });
        self.focus_active(window, cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    fn close_beside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.beside.take() {
            Some(Beside::Markdown) => {
                for doc in &self.docs {
                    doc.update(cx, |doc, cx| doc.close_mirror(cx));
                }
            }
            Some(Beside::Preview(preview)) => preview.update(cx, |p, _| p.release(window)),
            Some(Beside::Tab { .. } | Beside::Pick) | None => {}
        }
        self.schedule_flush(cx);
        cx.notify();
    }

    /// Close pane `start` (or the end one) of a split: the other one stays.
    fn close_pane(&mut self, start: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Beside::Tab { other, active_start }) = &self.beside
            && start == *active_start
            && let Some(ix) = self.docs.iter().position(|d| d == other)
        {
            // The active tab's pane closes: the one beside takes over.
            self.beside = None;
            self.activate(ix, window, cx);
        }
        self.close_beside(window, cx);
        self.focus_active(window, cx);
    }

    /// What is beside follows the active tab: the tab beside it can't be the
    /// active one, the Markdown and the pages show the active tab.
    fn sync_beside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else {
            self.beside = None;
            return;
        };
        match &self.beside {
            Some(Beside::Tab { other, .. }) if *other == doc || !self.docs.contains(other) => self.beside = None,
            Some(Beside::Pick) if self.docs.len() < 2 => self.beside = None,
            Some(Beside::Markdown) => {
                if doc.read(cx).text_only.is_some() || doc.read(cx).is_source_mode() {
                    self.close_beside(window, cx);
                    return;
                }
                for other in &self.docs {
                    if *other != doc && other.read(cx).mirror.is_some() {
                        other.update(cx, |other, cx| other.close_mirror(cx));
                    }
                }
                if doc.read(cx).mirror.is_none() {
                    doc.update(cx, |doc, cx| doc.open_mirror(window, cx));
                }
            }
            Some(Beside::Preview(preview)) => {
                let preview = preview.clone();
                preview.update(cx, |p, cx| p.set_doc(doc, cx));
            }
            _ => {}
        }
    }

    /// The split's line moved to `x`.
    fn resize_split(&mut self, x: f32, window: &Window, cx: &mut Context<Self>) {
        let window_width = f32::from(window.viewport_size().width);
        let (sidebar, assistant) = self.panel_widths(window_width, self.ui.typewriter);
        let width = window_width - sidebar - assistant;
        if width <= 2. * PANE_MIN {
            return;
        }
        let low = SPLIT_MIN.max(PANE_MIN / width);
        let split = ((x - sidebar) / width).clamp(low, 1. - low);
        if (split - self.ui.split).abs() > 0.001 {
            self.ui.split = split;
            cx.notify();
        }
    }

    /// The active tab and what is beside it, side by side; the line between
    /// them drags.
    fn render_split(
        &self,
        active: AnyElement,
        doc_view: &dyn Fn(&Document) -> AnyElement,
        rem: Pixels,
        (column, mirror_size): (Rems, Rems),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(beside) = &self.beside else { return active };
        let theme = cx.theme().clone();
        let active_title: SharedString = self.active_doc().map(|d| d.read(cx).title()).unwrap_or_default().into();
        let (title, body, extra, active_start): (SharedString, AnyElement, Option<AnyElement>, bool) = match beside {
            Beside::Tab { other, active_start } => {
                let doc = other.read(cx);
                let title = doc.title().into();
                let view = crate::rem_scope::rem_scope(rem, doc_view(doc));
                let ix = self.docs.iter().position(|d| d == other);
                // A click in it writes there: it becomes the active tab.
                let body = div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(view)
                    .capture_any_mouse_down(cx.listener(move |this, _, window, cx| {
                        if let Some(ix) = ix
                            && ix != this.active
                        {
                            this.activate(ix, window, cx);
                        }
                    }));
                (title, body.into_any_element(), None, *active_start)
            }
            Beside::Markdown => {
                let state = self.active_doc().and_then(|d| d.read(cx).mirror.as_ref().map(|m| m.state.clone()));
                let body = div()
                    .id("mirror")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .justify_center()
                    .py(rems(1.))
                    .children(state.map(|state| {
                        div().w_full().max_w(column).h_full().px(rems(1.)).child(
                            gpui_kit::component::input::Editor::new(&state)
                                .h_full()
                                .bordered(false)
                                .text_size(mirror_size),
                        )
                    }));
                ("Markdown".into(), crate::rem_scope::rem_scope(rem, body).into_any_element(), None, true)
            }
            Beside::Preview(preview) => {
                let export = icon_button("export-preview", IconName::Share, false, &theme)
                    .size(px(24.))
                    .tooltip(tip(t("command.export_pdf"), Some(Box::new(ExportPdf))))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(ExportPdf), cx));
                let body = div().flex_1().min_h_0().flex().flex_col().child(preview.clone());
                (t("menu.view.beside_preview").into(), body.into_any_element(), Some(export.into_any_element()), true)
            }
            Beside::Pick => (t("menu.view.open_beside").into(), self.render_pick(cx), None, true),
        };
        let pane = |header: Div, body: AnyElement| div().flex().flex_col().min_w_0().h_full().child(header).child(body);
        let active_pane = pane(self.pane_header(active_start, active_title, true, None, cx), active);
        let other_pane = pane(self.pane_header(!active_start, title, false, extra, cx), body);
        let (start, end) = if active_start { (active_pane, other_pane) } else { (other_pane, active_pane) };
        let split = self.ui.split;
        div()
            .relative()
            .flex()
            .row_dir()
            .flex_1()
            .min_h_0()
            .child(start.flex_none().w(relative(split)).border_e1().border_color(theme.border))
            .child(end.flex_1())
            .child(self.resize_handle(Panel::Split, cx).inset_s(relative(split)).margin_s(px(-3.)))
            .into_any_element()
    }

    /// A pane's title, and × to close it (the other pane stays).
    fn pane_header(&self, start: bool, title: SharedString, on: bool, extra: Option<AnyElement>, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme().clone();
        div()
            .flex()
            .row_dir()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .h(px(30.))
            .pad_s(px(14.))
            .pad_e(px(4.))
            .border_b_1()
            .border_color(theme.border)
            .text_size(px(12.))
            .text_color(if on { theme.foreground } else { theme.muted_foreground })
            .child(div().flex_1().min_w_0().truncate().child(title))
            .children(extra)
            .child(
                icon_button(if start { "close-start-pane" } else { "close-end-pane" }, IconName::X, false, &theme)
                    .size(px(24.))
                    .tooltip(tip(t("split.close_pane"), None))
                    .on_click(cx.listener(move |this, _, window, cx| this.close_pane(start, window, cx))),
            )
    }

    /// Beside, before something is chosen: the other tabs, and Quick Open
    /// for a file not open yet.
    fn render_pick(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let row = |id: ElementId, label: SharedString, hint: Option<String>| {
            div()
                .id(id)
                .flex()
                .row_dir()
                .items_center()
                .gap(px(10.))
                .px(px(12.))
                .py(px(7.))
                .rounded(px(7.))
                .cursor_pointer()
                .text_size(px(13.))
                .hover(|s| s.bg(theme.secondary))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(hint.map(|hint| {
                    div()
                        .flex_none()
                        .max_w(px(220.))
                        .truncate()
                        .text_size(px(11.5))
                        .text_color(theme.muted_foreground)
                        .child(hint)
                }))
        };
        let mut list = div()
            .id("pick-beside")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(12.))
            .child(div().px(px(12.)).py(px(8.)).text_size(px(12.)).text_color(theme.muted_foreground).child(t("split.pick_hint")));
        for (ix, doc) in self.docs.iter().enumerate() {
            if ix == self.active {
                continue;
            }
            let doc = doc.read(cx);
            let hint = doc.path.as_deref().and_then(Path::parent).map(tilde);
            list = list.child(
                row(("pick-tab", ix).into(), doc.title().into(), hint)
                    .on_click(cx.listener(move |this, _, window, cx| this.show_beside(ix, window, cx))),
            );
        }
        list.child(div().h(px(1.)).my(px(6.)).mx(px(12.)).bg(theme.border))
            .child(row("pick-quick-open".into(), t("menu.file.quick_open").into(), None).on_click(cx.listener(
                |this, _, window, cx| {
                    // What is chosen there goes beside.
                    this.quick_open = None;
                    this.on_quick_open(&QuickOpen, window, cx);
                    this.quick_open_beside = true;
                },
            )))
            .into_any_element()
    }

    fn on_open_beside_tab(&mut self, _: &OpenBesideTab, window: &mut Window, cx: &mut Context<Self>) {
        self.open_beside(BesideKind::Tab, window, cx);
    }

    fn on_open_beside_markdown(&mut self, _: &OpenBesideMarkdown, window: &mut Window, cx: &mut Context<Self>) {
        self.open_beside(BesideKind::Markdown, window, cx);
    }

    fn on_open_beside_preview(&mut self, _: &OpenBesidePreview, window: &mut Window, cx: &mut Context<Self>) {
        self.open_beside(BesideKind::Preview, window, cx);
    }

    fn on_close_split(&mut self, _: &CloseSplit, window: &mut Window, cx: &mut Context<Self>) {
        self.close_beside(window, cx);
        self.focus_active(window, cx);
    }

    // ---- windows ----------------------------------------------------------

    /// The window's close button, or ⇧⌘W. The last window quits (hot exit,
    /// everything comes back); another one asks about its unsaved tabs and
    /// closes once each is saved or let go. Whether it may close now.
    fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if Windows::count(cx) <= 1 {
            self.flush_blocking(cx);
            cx.defer(|cx| cx.quit());
            return true;
        }
        let dirty: Vec<_> = self.docs.iter().filter(|d| d.read(cx).is_dirty()).cloned().collect();
        if dirty.is_empty() {
            self.forget_window(cx);
            return true;
        }
        self.closing = true;
        self.close_dirty_in_turn(dirty, None, window, cx);
        false
    }

    /// The questions about unsaved tabs are answered: close the window if
    /// none is left (a Save As panel may still be open for one).
    fn finish_closing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.closing || self.docs.iter().any(|d| d.read(cx).is_dirty()) {
            return;
        }
        self.forget_window(cx);
        window.remove_window();
    }

    /// This window leaves the session, with its tabs' buffers.
    fn forget_window(&mut self, cx: &mut Context<Self>) {
        self.closing = false;
        for doc in std::mem::take(&mut self.docs) {
            self.closed.push(doc.read(cx).id.clone());
        }
        Windows::unregister(cx.entity_id(), cx);
        self.flush_blocking(cx);
        // Writes still queued finish after the window is gone: they remove
        // the buffers of tabs closed just before.
        if let Some(chain) = self.flush_chain.take() {
            chain.detach();
        }
        self.gone = true;
        self.update_watches(cx);
    }

    fn on_close_window(&mut self, _: &CloseWindow, window: &mut Window, cx: &mut Context<Self>) {
        if self.request_close(window, cx) {
            window.remove_window();
        }
    }

    /// Tab `ix` goes to a window of its own, with its unsaved text, caret
    /// and mode (not its undo history).
    fn move_to_new_window(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.docs.get(ix).cloned() else { return };
        if self.docs.len() < 2 {
            return;
        }
        let mut record = doc.read(cx).record(cx);
        record.id = SessionStore::new_id();
        let written = {
            let doc = doc.read(cx);
            let store = &self.persist.store;
            if !doc.is_dirty() {
                Ok(())
            } else if doc.path.is_some() {
                store.write_base(&record.id, &doc.base).and_then(|()| store.write_buffer(&record.id, &doc.source(cx)))
            } else {
                store.write_buffer(&record.id, &doc.source(cx))
            }
        };
        if let Err(e) = written {
            self.status = tf("status.session_save_failed", &[("error", &e)]).into();
            cx.notify();
            return;
        }
        self.remove_tab(ix, window, cx);
        cx.defer(move |cx| Windows::open_new(vec![record], Vec::new(), None, cx));
    }

    /// File or folder `path` in a new window. A file open in this window
    /// moves there; one open in another window is shown there.
    fn open_in_new_window(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let path = std::fs::canonicalize(&path).unwrap_or(path);
        if path.is_dir() {
            cx.defer(move |cx| Windows::open_new(Vec::new(), Vec::new(), Some(path), cx));
        } else if let Some(ix) = self.tab_of(&path, cx) {
            self.move_to_new_window(ix, window, cx);
        } else if let Some((handle, workspace, ix)) = Windows::find_path(&path, cx.entity_id(), cx) {
            cx.defer(move |cx| Windows::show_tab(handle, workspace, ix, cx));
        } else {
            cx.defer(move |cx| Windows::open_new(Vec::new(), vec![path], None, cx));
        }
    }

    // ---- files ------------------------------------------------------------

    /// Open files as tabs; a folder becomes the sidebar's root.
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        for path in paths {
            if path.is_dir() {
                self.set_tree_root(std::fs::canonicalize(&path).unwrap_or(path), cx);
            } else {
                self.open_path(path, window, cx);
            }
        }
        if let Some(doc) = self.active_doc().cloned() {
            Document::focus(&doc, window, cx);
        }
        self.update_watches(cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    pub fn open_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let path = std::fs::canonicalize(&path).unwrap_or(path);
        if let Some(ix) = self.tab_of(&path, cx) {
            self.activate(ix, window, cx);
            return;
        }
        // A file has one tab in the app: open in another window, that one
        // comes forward.
        if let Some((handle, workspace, ix)) = Windows::find_path(&path, cx.entity_id(), cx) {
            cx.defer(move |cx| Windows::show_tab(handle, workspace, ix, cx));
            return;
        }
        let id = SessionStore::new_id();
        let p = path.clone();
        match self.new_document(window, cx, move |window, cx| Document::open(id, p, window, cx)) {
            Ok(doc) => {
                let replace_blank = self
                    .active_doc()
                    .is_some_and(|d| d.read(cx).is_blank(cx));
                if replace_blank {
                    let old = self.docs[self.active].read(cx).id.clone();
                    self.closed.push(old);
                    self.docs[self.active] = doc;
                } else {
                    let at = (self.active + 1).min(self.docs.len());
                    self.docs.insert(at, doc);
                    self.active = at;
                }
                if let Some(tree) = self.tree.as_mut()
                    && tree.contains(&path)
                {
                    tree.reveal(&path);
                }
                self.hovered_link = None;
                Windows::remember_file(&path, cx);
                self.status = SharedString::default();
            }
            Err(e) => self.status = tf("status.open_failed", &[("error", &e)]).into(),
        }
        self.update_watches(cx);
        self.focus_active(window, cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    /// The tab showing file `path`.
    pub fn tab_of(&self, path: &Path, cx: &App) -> Option<usize> {
        self.docs.iter().position(|d| d.read(cx).path.as_deref() == Some(path))
    }

    /// Show tab `ix`: its file was asked for in another window.
    pub fn show_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.activate(ix, window, cx);
    }

    fn new_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_tab_with("", window, cx);
    }

    /// A new untitled tab holding `text` (unsaved), after the active one.
    pub fn new_tab_with(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let id = SessionStore::new_id();
        let text = text.to_string();
        if let Ok(doc) = self.new_document(window, cx, move |window, cx| Ok(Document::untitled_with(id, &text, window, cx))) {
            let at = (self.active + 1).min(self.docs.len());
            self.docs.insert(at, doc);
            self.active = at;
        }
        self.focus_active(window, cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix < self.docs.len() {
            // The tab beside becomes the active one; the active one goes
            // beside, each staying in its pane.
            if let (Some(Beside::Tab { other, active_start }), Some(current)) = (self.beside.as_mut(), self.docs.get(self.active))
                && self.docs[ix] == *other
            {
                *other = current.clone();
                *active_start = !*active_start;
            }
            self.active = ix;
            self.hovered_link = None;
            self.focus_active(window, cx);
            self.schedule_flush(cx);
            cx.notify();
        }
    }

    fn close_tab_at(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.docs.get(ix).cloned() else { return };
        if !doc.read(cx).is_dirty() {
            self.remove_tab(ix, window, cx);
            return;
        }
        let title = doc.read(cx).title();
        let answer = window.prompt(
            PromptLevel::Warning,
            &tf("dialog.save_changes", &[("title", &title)]),
            Some(t("dialog.save_changes.detail")),
            &[t("dialog.save"), t("dialog.dont_save"), t("dialog.cancel")],
            cx,
        );
        let doc = doc.downgrade();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(doc) = doc.upgrade() else { return };
                let Some(ix) = this.docs.iter().position(|d| d == &doc) else { return };
                match choice {
                    0 => this.save_doc(ix, false, true, window, cx),
                    1 => this.remove_tab(ix, window, cx),
                    _ => {}
                }
            });
        })
        .detach();
    }

    /// Which tabs a "close…" command takes, around tab `ix`.
    fn tabs_to_close(&self, which: CloseWhich, ix: usize) -> Vec<Entity<Document>> {
        self.docs
            .iter()
            .enumerate()
            .filter(|(i, _)| match which {
                CloseWhich::Others => *i != ix,
                CloseWhich::Right => *i > ix,
                CloseWhich::Left => *i < ix,
                CloseWhich::All => true,
            })
            .map(|(_, d)| d.clone())
            .collect()
    }

    /// Close several tabs, like Chrome's tab menu. Saved ones go at once;
    /// each one with changes is shown and asked about in turn, and Cancel
    /// stops there. Tab `keep` (if any) becomes the active one.
    fn close_tabs(&mut self, which: CloseWhich, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let docs = self.tabs_to_close(which, ix);
        let keep = (which != CloseWhich::All).then(|| self.docs.get(ix).cloned()).flatten();
        let (dirty, clean): (Vec<_>, Vec<_>) = docs.into_iter().partition(|d| d.read(cx).is_dirty());
        for doc in clean {
            if let Some(i) = self.docs.iter().position(|d| d == &doc) {
                self.remove_tab(i, window, cx);
            }
        }
        if let Some(i) = keep.as_ref().and_then(|k| self.docs.iter().position(|d| d == k)) {
            self.activate(i, window, cx);
        }
        self.close_dirty_in_turn(dirty, keep, window, cx);
    }

    fn close_dirty_in_turn(
        &mut self,
        mut rest: Vec<Entity<Document>>,
        keep: Option<Entity<Document>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if rest.is_empty() {
            self.finish_closing(window, cx);
            return;
        }
        let doc = rest.remove(0);
        let Some(ix) = self.docs.iter().position(|d| d == &doc) else {
            return self.close_dirty_in_turn(rest, keep, window, cx);
        };
        self.activate(ix, window, cx);
        let title = doc.read(cx).title();
        let answer = window.prompt(
            PromptLevel::Warning,
            &tf("dialog.save_changes", &[("title", &title)]),
            Some(t("dialog.save_changes.detail")),
            &[t("dialog.save"), t("dialog.dont_save"), t("dialog.cancel")],
            cx,
        );
        let doc = doc.downgrade();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(ix) = doc.upgrade().and_then(|doc| this.docs.iter().position(|d| d == &doc)) {
                    match choice {
                        0 => this.save_doc(ix, false, true, window, cx),
                        1 => this.remove_tab(ix, window, cx),
                        _ => {
                            this.closing = false;
                            return;
                        }
                    }
                }
                if rest.is_empty()
                    && let Some(i) = keep.as_ref().and_then(|k| this.docs.iter().position(|d| d == k))
                {
                    this.activate(i, window, cx);
                }
                this.close_dirty_in_turn(rest, keep, window, cx);
            });
        })
        .detach();
    }

    fn on_close_other_tabs(&mut self, _: &CloseOtherTabs, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tabs(CloseWhich::Others, self.active, window, cx);
    }
    fn on_close_tabs_right(&mut self, _: &CloseTabsToRight, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tabs(CloseWhich::Right, self.active, window, cx);
    }
    fn on_close_tabs_left(&mut self, _: &CloseTabsToLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tabs(CloseWhich::Left, self.active, window, cx);
    }
    fn on_close_all_tabs(&mut self, _: &CloseAllTabs, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tabs(CloseWhich::All, self.active, window, cx);
    }

    fn remove_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.docs.remove(ix);
        self.closed.push(doc.read(cx).id.clone());
        if self.docs.is_empty() {
            self.active = 0;
            self.new_tab(window, cx);
        } else if self.active >= ix && self.active > 0 {
            self.active -= 1;
        }
        self.update_watches(cx);
        self.focus_active(window, cx);
        self.flush(cx);
        cx.notify();
    }

    /// Save tab `ix`, asking for a path when it has none or `ask` is set.
    /// `close` closes the tab after a successful save.
    fn save_doc(&mut self, ix: usize, ask: bool, close: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.docs.get(ix).cloned() else { return };
        let current = doc.read(cx).path.clone();
        if let (Some(path), false) = (current.clone(), ask) {
            self.finish_save(&doc, path, close, window, cx);
            return;
        }
        let dir = current
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| self.tree.as_ref().map(|t| t.root.clone()))
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_default();
        let name = current
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| suggested_name(&doc.read(cx).source(cx)));
        let target = cx.prompt_for_new_path(&dir, Some(&name));
        let doc = doc.downgrade();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = target.await else {
                // Not saved: a window waiting to close stays.
                let _ = this.update(cx, |this, _| this.closing = false);
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(doc) = doc.upgrade() {
                    this.finish_save(&doc, path, close, window, cx);
                }
            });
        })
        .detach();
    }

    fn finish_save(&mut self, doc: &Entity<Document>, path: PathBuf, close: bool, window: &mut Window, cx: &mut Context<Self>) {
        let saved = path.clone();
        match doc.update(cx, |doc, cx| doc.save_to(path, cx)) {
            Ok(()) => {
                self.status = t("status.saved").into();
                if close && let Some(ix) = self.docs.iter().position(|d| d == doc) {
                    self.remove_tab(ix, window, cx);
                }
            }
            Err(e) => {
                self.status = tf("status.save_failed", &[("error", &e)]).into();
                self.closing = false;
            }
        }
        self.finish_closing(window, cx);
        self.git.update(cx, |git, cx| git.saved(&saved, cx));
        self.update_watches(cx);
        self.flush(cx);
        cx.notify();
    }

    fn set_tree_root(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let mut tree = FileTree::new(root.clone());
        if let Some(path) = self.active_doc().and_then(|d| d.read(cx).path.clone()) {
            tree.reveal(&path);
        }
        self.tree = Some(tree);
        self.git.update(cx, |git, cx| git.set_root(Some(root.clone()), cx));
        self.folder_search.update(cx, |s, cx| s.set_root(Some(root.clone()), cx));
        Windows::remember_folder(&root, cx);
        self.ui.sidebar_root = Some(root);
        self.ui.sidebar_visible = true;
        self.ui.sidebar_tab = "files".into();
        self.update_watches(cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    /// The sidebar goes back to "No folder open"; the tabs stay.
    fn close_folder(&mut self, cx: &mut Context<Self>) {
        if self.tree.is_none() {
            return;
        }
        self.tree = None;
        self.git.update(cx, |git, cx| git.set_root(None, cx));
        self.folder_search.update(cx, |s, cx| s.set_root(None, cx));
        self.ui.sidebar_root = None;
        if self.ui.sidebar_tab == "search" {
            self.ui.sidebar_tab = "files".into();
        }
        self.update_watches(cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    fn on_close_folder(&mut self, _: &CloseFolder, _: &mut Window, cx: &mut Context<Self>) {
        self.close_folder(cx);
    }

    fn update_watches(&mut self, cx: &App) {
        let root = self.tree.as_ref().map(|t| t.root.clone());
        let mut wanted: HashSet<(PathBuf, bool)> = HashSet::new();
        for doc in &self.docs {
            if let Some(dir) = doc.read(cx).path.as_deref().and_then(Path::parent)
                // Inside the sidebar's folder: its recursive watch covers it.
                // A second, non-recursive watch on the same folder would
                // replace the recursive one and hide changes in subfolders.
                && !root.as_deref().is_some_and(|root| dir.starts_with(root))
            {
                wanted.insert((dir.to_path_buf(), false));
            }
        }
        if let Some(root) = root {
            wanted.insert((root, true));
        }
        self.watcher.set(wanted);
    }

    fn on_fs_changes(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let paths: HashSet<PathBuf> = paths.into_iter().collect();
        if let Some(root) = self.tree.as_ref().map(|t| t.root.clone())
            && paths.iter().any(|p| p.starts_with(&root))
        {
            self.git.update(cx, |git, cx| git.refresh(cx));
        }
        if let Some(tree) = self.tree.as_mut() {
            for path in &paths {
                if tree.contains(path) {
                    tree.invalidate(path);
                }
            }
        }
        for doc in self.docs.clone() {
            let hit = doc
                .read(cx)
                .path
                .as_ref()
                .is_some_and(|p| paths.contains(p));
            if hit {
                doc.update(cx, |doc, cx| doc.on_disk_changed(window, cx));
            }
        }
        cx.notify();
    }

    // ---- actions ----------------------------------------------------------

    fn on_new(&mut self, _: &NewFile, window: &mut Window, cx: &mut Context<Self>) {
        self.new_tab(window, cx);
    }

    fn on_open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t("dialog.open").into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                for path in paths {
                    this.open_path(path, window, cx);
                }
            });
        })
        .detach();
    }

    fn on_open_folder(&mut self, _: &OpenFolder, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t("dialog.open_folder").into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else { return };
            let Some(root) = paths.pop() else { return };
            let _ = this.update(cx, |this, cx| this.set_tree_root(root, cx));
        })
        .detach();
    }

    fn on_save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        self.save_doc(self.active, false, false, window, cx);
    }

    fn on_save_as(&mut self, _: &SaveAs, window: &mut Window, cx: &mut Context<Self>) {
        self.save_doc(self.active, true, false, window, cx);
    }

    fn on_close_tab(&mut self, _: &CloseTab, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tab_at(self.active, window, cx);
    }

    fn on_next_tab(&mut self, _: &NextTab, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.docs.len().max(1);
        self.activate((self.active + 1) % n, window, cx);
    }

    fn on_prev_tab(&mut self, _: &PrevTab, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.docs.len().max(1);
        self.activate((self.active + n - 1) % n, window, cx);
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.ui.sidebar_visible = !self.ui.sidebar_visible;
        self.schedule_flush(cx);
        cx.notify();
    }

    fn on_show_files(&mut self, _: &ShowFiles, _: &mut Window, cx: &mut Context<Self>) {
        self.ui.sidebar_visible = true;
        self.ui.sidebar_tab = "files".into();
        self.schedule_flush(cx);
        cx.notify();
    }

    fn on_show_outline(&mut self, _: &ShowOutline, _: &mut Window, cx: &mut Context<Self>) {
        self.ui.sidebar_visible = true;
        self.ui.sidebar_tab = "outline".into();
        self.schedule_flush(cx);
        cx.notify();
    }

    fn on_quit(&mut self, _: &Quit, _: &mut Window, cx: &mut Context<Self>) {
        // Every window writes its session as the app quits (`on_app_quit`);
        // repositories that sync by themselves send what was saved first.
        crate::git_sync::quit(cx);
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        let dark = !cx.theme().mode.is_dark();
        crate::appearance::AppSettings::update(cx, |s| {
            s.theme = if dark { note_core::settings::THEME_DARK } else { note_core::settings::THEME_LIGHT }.into()
        });
    }

    fn on_toggle_source(&mut self, _: &ToggleSource, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(doc) = self.active_doc().cloned() {
            if doc.read(cx).text_only.is_some() {
                self.status = t("status.text_only").into();
                cx.notify();
                return;
            }
            // Source mode shows the Markdown in place of the page.
            if matches!(self.beside, Some(Beside::Markdown)) {
                self.close_beside(window, cx);
            }
            doc.update(cx, |doc, cx| doc.toggle_source(window, cx));
            // The other view has its own search: run the query there.
            if let Some(find) = self.find.clone() {
                find.update(cx, |f, cx| f.search(cx));
            }
            Document::focus(&doc, window, cx);
        }
    }

    // ---- find, folder search, quick open, recent ------------------------------

    fn open_find(&mut self, replace: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        // Text selected in the document becomes the query (not the match
        // the bar itself selected).
        let text = doc
            .read(cx)
            .has_focus(window, cx)
            .then(|| doc.read(cx).selection_for_find(cx))
            .flatten();
        let find = match self.find.clone() {
            Some(find) => find,
            None => {
                let find = cx.new(|cx| FindBar::new(window, cx));
                self._subscriptions.push(cx.subscribe_in(&find, window, |this, _, event: &FindEvent, window, cx| match event {
                    FindEvent::Close => this.close_find(window, cx),
                }));
                self.find = Some(find.clone());
                find
            }
        };
        find.update(cx, |f, cx| {
            f.set_document(&doc, cx);
            f.show(replace, text, window, cx);
        });
        cx.notify();
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(find) = self.find.take() {
            find.update(cx, |f, cx| f.end(cx));
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    fn on_find(&mut self, _: &Find, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(false, window, cx);
    }

    fn on_find_replace(&mut self, _: &FindReplace, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(true, window, cx);
    }

    fn on_find_next(&mut self, _: &FindNext, window: &mut Window, cx: &mut Context<Self>) {
        match self.find.clone() {
            Some(find) => find.update(cx, |f, cx| f.step(true, cx)),
            None => self.open_find(false, window, cx),
        }
    }

    fn on_find_previous(&mut self, _: &FindPrevious, window: &mut Window, cx: &mut Context<Self>) {
        match self.find.clone() {
            Some(find) => find.update(cx, |f, cx| f.step(false, cx)),
            None => self.open_find(false, window, cx),
        }
    }

    /// ⇧⌘F: the sidebar's Search tab, with the selection as the query.
    fn on_search_folder(&mut self, _: &SearchFolder, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .active_doc()
            .filter(|d| d.read(cx).has_focus(window, cx))
            .and_then(|d| d.read(cx).selection_for_find(cx));
        self.ui.sidebar_visible = true;
        self.ui.typewriter = false;
        self.ui.sidebar_tab = "search".into();
        self.folder_search.update(cx, |s, cx| s.focus(text, window, cx));
        self.schedule_flush(cx);
        cx.notify();
    }

    /// A folder-search result was clicked: open the note there, with the
    /// find bar holding the same query.
    fn open_search_result(&mut self, path: PathBuf, query: String, case_sensitive: bool, range: std::ops::Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_path(path.clone(), window, cx);
        let Some(doc) = self.active_doc().cloned() else { return };
        let canonical = std::fs::canonicalize(&path).unwrap_or(path);
        if doc.read(cx).path.as_deref() != Some(canonical.as_path()) {
            return;
        }
        doc.update(cx, |d, cx| d.reveal_match(&query, case_sensitive, range, cx));
        if self.find.is_none() {
            let find = cx.new(|cx| FindBar::new(window, cx));
            self._subscriptions.push(cx.subscribe_in(&find, window, |this, _, event: &FindEvent, window, cx| match event {
                FindEvent::Close => this.close_find(window, cx),
            }));
            self.find = Some(find);
        }
        if let Some(find) = self.find.clone() {
            find.update(cx, |f, cx| {
                f.set_document(&doc, cx);
                f.set_query(&query, case_sensitive, window, cx);
            });
        }
        Document::focus(&doc, window, cx);
        cx.notify();
    }

    fn on_quick_open(&mut self, _: &QuickOpen, window: &mut Window, cx: &mut Context<Self>) {
        if self.quick_open.take().is_some() {
            self.quick_open_beside = false;
            self.focus_active(window, cx);
            cx.notify();
            return;
        }
        let root = self.tree.as_ref().map(|t| t.root.clone());
        let recent = Windows::recent_files(cx);
        let palette = cx.new(|cx| QuickOpenPalette::new(root, recent, window, cx));
        self._subscriptions.push(cx.subscribe_in(&palette, window, |this, _, event: &QuickOpenEvent, window, cx| {
            this.quick_open = None;
            let beside = std::mem::take(&mut this.quick_open_beside);
            match event {
                QuickOpenEvent::Open(path) if beside => this.open_path_beside(path.clone(), window, cx),
                QuickOpenEvent::Open(path) => this.open_paths(vec![path.clone()], window, cx),
                QuickOpenEvent::Dismiss => this.focus_active(window, cx),
            }
            cx.notify();
        }));
        self.quick_open = Some(palette);
        cx.notify();
    }

    fn on_clone_repository(&mut self, _: &CloneRepository, window: &mut Window, cx: &mut Context<Self>) {
        self.open_sync_setup(SetupKind::Clone, window, cx);
    }

    /// The card that sets git sync up: cloning, syncing the folder, signing
    /// in again.
    fn open_sync_setup(&mut self, kind: SetupKind, window: &mut Window, cx: &mut Context<Self>) {
        self.quick_open = None;
        let card = cx.new(|cx| SyncSetup::new(kind, window, cx));
        self._subscriptions.push(cx.subscribe_in(&card, window, |this, _, event: &SetupEvent, window, cx| {
            this.sync_setup = None;
            match event {
                SetupEvent::Dismiss => {}
                // Into this window when it has no folder, else a new one.
                SetupEvent::Cloned(dest) if this.tree.is_none() => this.set_tree_root(dest.clone(), cx),
                SetupEvent::Cloned(dest) => {
                    let dest = dest.clone();
                    cx.defer(move |cx| Windows::open_new(Vec::new(), Vec::new(), Some(dest), cx));
                }
                SetupEvent::Connected => this.git.update(cx, |git, cx| git.connected(cx)),
                SetupEvent::SignedIn => this.git.update(cx, |git, cx| git.signed_in(cx)),
            }
            this.focus_active(window, cx);
            cx.notify();
        }));
        self.sync_setup = Some(card);
        cx.notify();
    }

    fn on_open_recent(&mut self, action: &OpenRecent, window: &mut Window, cx: &mut Context<Self>) {
        let path = PathBuf::from(&action.path);
        if !path.exists() {
            Windows::forget_recent(&path, cx);
            self.schedule_flush(cx);
            self.status = tf("status.open_failed", &[("error", &tilde(&path))]).into();
            cx.notify();
            return;
        }
        self.open_paths(vec![path], window, cx);
    }

    fn on_clear_recent(&mut self, _: &ClearRecent, _: &mut Window, cx: &mut Context<Self>) {
        Windows::clear_recent(cx);
        self.schedule_flush(cx);
    }

    /// Files dropped on the window. Notes and folders open; on the page,
    /// other files go into the document (pictures shown, the rest linked).
    fn drop_paths(&mut self, paths: Vec<PathBuf>, on_page: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (open, insert): (Vec<PathBuf>, Vec<PathBuf>) = paths
            .into_iter()
            .partition(|p| p.is_dir() || note_core::filekind::is_markdown_path(p));
        if !insert.is_empty() {
            match self.active_doc().cloned() {
                Some(doc) if on_page && doc.read(cx).text_only.is_none() => {
                    let at = window.mouse_position();
                    doc.update(cx, |d, cx| d.insert_files(&insert, Some(at), window, cx));
                    Document::focus(&doc, window, cx);
                }
                _ => {
                    // Off the page: other text files open as tabs.
                    let texts: Vec<PathBuf> = insert.into_iter().filter(|p| !crate::document::is_picture(p)).collect();
                    self.open_paths(texts, window, cx);
                }
            }
        }
        self.open_paths(open, window, cx);
        cx.notify();
    }

    /// Offer completions for what is typed before the caret. `typed`: the
    /// text changed (a list may open); otherwise only one already open
    /// follows the caret or closes.
    fn update_completion(&mut self, typed: bool, cx: &mut Context<Self>) {
        if !typed && self.completion.is_none() {
            return;
        }
        let Some(doc) = self.active_doc().cloned() else { return };
        let prefix = doc.read(cx).editor.read(cx).caret_prefix().map(str::to_string);
        let Some(prefix) = prefix.filter(|_| doc.read(cx).source_view.is_none()) else {
            self.completion = None;
            cx.notify();
            return;
        };
        let root = self.tree.as_ref().map(|t| t.root.clone());
        let wiki = washi_shared::complete::wiki_query(&prefix).is_some();
        if wiki && let Some(root) = &root {
            // The notes are listed when a `[[` starts, then reused.
            let stale = self.notes_cache.as_ref().is_none_or(|(r, _)| r != root)
                || washi_shared::complete::wiki_query(&prefix) == Some("");
            if stale {
                self.notes_cache = Some((root.clone(), note_core::search::notes_in(root, 20_000)));
            }
        }
        let notes = match (&self.notes_cache, &root) {
            (Some((r, notes)), Some(root)) if r == root => notes.clone(),
            _ => doc
                .read(cx)
                .path
                .as_deref()
                .and_then(Path::parent)
                .map(|dir| note_core::search::notes_in(dir, 2_000))
                .unwrap_or_default(),
        };
        let emoji = crate::appearance::AppSettings::get(cx).emoji_shortcodes;
        let next = washi_shared::complete::complete(&prefix, &notes, root.as_deref(), emoji);
        // Keep the choice while the same kind of list stays open.
        self.completion = match (next, self.completion.take()) {
            (Some(mut next), Some(old)) if old.kind == next.kind => {
                next.selected = old.selected.min(next.items.len().saturating_sub(1));
                Some(next)
            }
            (next, _) if typed => next,
            _ => None,
        };
        cx.notify();
    }

    /// Put completion `index` in place of the typed query.
    fn accept_completion(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(completion) = self.completion.take() else { return };
        let Some(item) = completion.items.get(index).cloned() else { return };
        let Some(doc) = self.active_doc().cloned() else { return };
        let editor = doc.read(cx).editor.clone();
        editor.update(cx, |state, cx| {
            let Ok(mut range) = state.capture_suffix(completion.replace) else { return };
            // A `[[` typed with pairs on already has its `]]`.
            let closed = state
                .model()
                .caret()
                .and_then(|c| state.model().document().leaves().find(|l| l.id() == c.block).and_then(|l| l.text().map(|t| t[c.offset..].starts_with("]]"))))
                .unwrap_or(false);
            let text = match completion.kind {
                washi_shared::complete::Kind::Wiki if !closed => format!("{}]]", item.insert),
                _ => item.insert.clone(),
            };
            if state.replace_captured(&mut range, &text, cx).is_ok()
                && completion.kind == washi_shared::complete::Kind::Wiki
                && closed
                && let Some(caret) = state.model().caret()
            {
                let after = markdown_editor::BlockPosition::new(caret.block, caret.offset + 2);
                let _ = state.set_selection(markdown_editor::BlockSelection::caret(after), cx);
            }
        });
        Document::focus(&doc, window, cx);
        cx.notify();
    }

    /// The spelling choice in the page menu: a guess replaces the word;
    /// otherwise the word is learned (`learn`) or ignored for this session.
    fn fix_spelling(&mut self, word: &Misspelling, guess: Option<String>, learn: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = word.doc.upgrade() else { return };
        let editor = doc.read(cx).editor.clone();
        match guess {
            Some(guess) => editor.update(cx, |e, cx| e.replace_word(word.block, word.range.clone(), &guess, cx)),
            None => {
                if learn {
                    crate::spelling::learn(&word.word);
                } else {
                    crate::spelling::ignore(&word.word);
                }
                // Every open document checks again.
                for doc in &self.docs {
                    let editor = doc.read(cx).editor.clone();
                    editor.update(cx, |e, cx| e.recheck_spelling(cx));
                }
            }
        }
        Document::focus(&doc, window, cx);
        cx.notify();
    }

    /// The page's right-click menu at window point `at`: the spelling of a
    /// misspelled word first, then the clipboard, formatting, paragraph
    /// styles, inserts and, in a table, its rows and columns. The caret
    /// stays where it was: the commands act on it and the selection.
    fn open_page_menu(
        &mut self,
        doc: Entity<Document>,
        at: Point<Pixels>,
        misspelled: Option<(markdown_editor::BlockId, std::ops::Range<usize>, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = doc.read(cx).focus_handle(cx);
        let (selected, in_table, delete_line) = {
            let editor = doc.read(cx).editor.read(cx);
            (!editor.selection().is_collapsed(), editor.caret_in_table(), editor.table_delete_edit())
        };
        let spelling = misspelled.map(|(block, range, word)| {
            let text = doc
                .read(cx)
                .editor
                .read(cx)
                .model()
                .document()
                .leaves()
                .find(|l| l.id() == block)
                .and_then(|l| l.text().map(str::to_string))
                .unwrap_or_default();
            let guesses = crate::spelling::guesses(&text, range.clone());
            (Misspelling { doc: doc.downgrade(), block, range, word }, guesses)
        });
        let typewriter = self.ui.typewriter;
        let this = cx.entity().downgrade();
        let menu = PopupMenu::build(window, cx, move |mut menu, window, cx| {
            menu = menu.action_context(target.clone()).min_w(px(200.));
            if let Some((word, guesses)) = &spelling {
                if guesses.is_empty() {
                    menu = menu.label(t("spell.no_guesses"));
                }
                for guess in guesses {
                    let (this, word, guess) = (this.clone(), word.clone(), guess.clone());
                    menu = menu.item(PopupMenuItem::new(guess.clone()).on_click(move |_, window, cx| {
                        let _ = this.update(cx, |this, cx| this.fix_spelling(&word, Some(guess.clone()), false, window, cx));
                    }));
                }
                menu = menu.separator();
                for (key, learn) in [("spell.learn", true), ("spell.ignore", false)] {
                    let (this, word) = (this.clone(), word.clone());
                    menu = menu.item(PopupMenuItem::new(t(key)).on_click(move |_, window, cx| {
                        let _ = this.update(cx, |this, cx| this.fix_spelling(&word, None, learn, window, cx));
                    }));
                }
                menu = menu.separator();
            }
            menu = menu
                .item(menu_action("menu.edit.cut", Box::new(Cut)).disabled(!selected))
                .item(menu_action("menu.edit.copy", Box::new(Copy)).disabled(!selected))
                .item(menu_action("menu.edit.paste", Box::new(Paste)))
                .item(menu_action("menu.edit.paste_plain", Box::new(PastePlain)))
                .separator()
                .submenu(t("menu.format"), window, cx, |menu, _, cx| {
                    menu.item(menu_action("menu.format.bold", editor_action(cx, "block_editor::ToggleBold")))
                        .item(menu_action("menu.format.italic", editor_action(cx, "block_editor::ToggleItalic")))
                        .item(menu_action("menu.format.strikethrough", Box::new(Strikethrough)))
                        .item(menu_action("menu.format.highlight", Box::new(Highlight)))
                        .item(menu_action("menu.format.inline_code", editor_action(cx, "block_editor::ToggleCode")))
                        .separator()
                        .item(menu_action("menu.format.link", editor_action(cx, "block_editor::EditLink")))
                })
                .submenu(t("menu.paragraph_style"), window, cx, |menu, _, cx| {
                    let heading = |n: u8, action: Box<dyn Action>| {
                        PopupMenuItem::new(tf("menu.format.heading", &[("n", &n)])).action(action)
                    };
                    menu.item(menu_action("menu.format.paragraph", editor_action(cx, "block_editor::NormalText")))
                        .item(heading(1, Box::new(Heading1)))
                        .item(heading(2, Box::new(Heading2)))
                        .item(heading(3, Box::new(Heading3)))
                        .item(heading(4, Box::new(Heading4)))
                        .item(heading(5, Box::new(Heading5)))
                        .item(heading(6, Box::new(Heading6)))
                        .separator()
                        .item(menu_action("menu.format.quote", Box::new(Quote)))
                        .item(menu_action("menu.format.bullet_list", Box::new(BulletList)))
                        .item(menu_action("menu.format.numbered_list", Box::new(NumberedList)))
                        .item(menu_action("menu.format.task_list", Box::new(TaskList)))
                })
                .submenu(t("menu.insert"), window, cx, |menu, _, _| {
                    menu.item(menu_action("menu.format.table", Box::new(InsertTable)))
                        .item(menu_action("menu.format.picture", Box::new(InsertPicture)))
                        .separator()
                        .item(menu_action("menu.format.code_block", Box::new(CodeBlock)))
                        .item(menu_action("menu.format.math_block", Box::new(MathBlock)))
                        .item(menu_action("menu.format.horizontal_rule", Box::new(HorizontalRule)))
                });
            if in_table {
                menu = menu.submenu(t("menu.format.table"), window, cx, move |menu, _, cx| {
                    let delete = match delete_line {
                        Some(markdown_editor::TableEdit::RemoveColumn) => "table.delete_column",
                        _ => "table.delete_row",
                    };
                    menu.item(menu_action("table.insert_row_above", editor_action(cx, "block_editor::TableInsertRowAbove")))
                        .item(menu_action("table.insert_row_below", editor_action(cx, "block_editor::TableInsertRowBelow")))
                        .separator()
                        .item(menu_action("table.insert_column_left", editor_action(cx, "block_editor::TableInsertColumnLeft")))
                        .item(menu_action("table.insert_column_right", editor_action(cx, "block_editor::TableInsertColumnRight")))
                        .separator()
                        .item(
                            menu_action(delete, editor_action(cx, "block_editor::TableDeleteLine"))
                                .disabled(delete_line.is_none()),
                        )
                });
            }
            if typewriter {
                menu = menu.separator().item(menu_action("menu.view.exit_typewriter", Box::new(ToggleTypewriter)));
            }
            menu
        });
        let dismissed = cx.subscribe_in(&menu, window, |this, menu, _: &DismissEvent, _, cx| {
            if this.page_menu.as_ref().is_some_and(|page| &page.menu == menu) {
                this.page_menu = None;
                cx.notify();
            }
        });
        menu.focus_handle(cx).focus(window, cx);
        self.page_menu = Some(PageMenu { menu, at, _dismissed: dismissed });
        cx.notify();
    }

    /// Insert → Picture…: what is chosen goes in at the caret, as if it
    /// were dropped there (pictures shown, other files linked).
    fn on_insert_picture(&mut self, _: &InsertPicture, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        if doc.read(cx).text_only.is_some() {
            return;
        }
        let paths = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        let doc = doc.downgrade();
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(paths))) = paths.await else { return };
            let _ = cx.update(|window, cx| {
                let Some(doc) = doc.upgrade() else { return };
                doc.update(cx, |d, cx| d.insert_files(&paths, None, window, cx));
                Document::focus(&doc, window, cx);
            });
        })
        .detach();
    }

    /// The language button on the code block with the caret, and its list.
    fn render_code_language(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(doc) = self.active_doc().cloned() else { return Vec::new() };
        if doc.read(cx).source_view.is_some() {
            return Vec::new();
        }
        let editor = doc.read(cx).editor.clone();
        let focused = doc.read(cx).has_focus(window, cx) || self.lang_picker.is_some();
        let Some(block) = editor.read(cx).code_block_at_caret().filter(|_| focused) else {
            self.lang_picker = None;
            return Vec::new();
        };
        let theme = cx.theme().clone();
        let label = block.lang.clone().filter(|l| !l.is_empty()).unwrap_or_else(|| t("code.language").to_string());
        // Over the block's own language label, in its top-right corner.
        let at = point(block.bounds.right() - px(6.), block.bounds.top() + px(4.));
        let current = block.lang.clone();
        let button = div()
            .id("code-language")
            .occlude()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(4.))
            .min_w(px(64.))
            .justify_end()
            .px(px(8.))
            .py(px(2.))
            .rounded(px(6.))
            .bg(theme.secondary)
            .text_size(px(11.5))
            .text_color(theme.muted_foreground)
            .cursor_pointer()
            .hover(|s| s.text_color(theme.foreground).bg(theme.secondary_hover))
            .tooltip(tip(t("code.choose_language"), None))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                if this.lang_picker.take().is_some() {
                    cx.notify();
                    return;
                }
                let picker = cx.new(|cx| washi_shared::code_lang::LangPicker::new(current.as_deref(), window, cx));
                this._subscriptions.push(cx.subscribe_in(&picker, window, |this, _, event: &washi_shared::code_lang::LangEvent, window, cx| {
                    this.lang_picker = None;
                    if let Some(doc) = this.active_doc().cloned() {
                        if let washi_shared::code_lang::LangEvent::Pick(lang) = event {
                            let editor = doc.read(cx).editor.clone();
                            let lang = lang.clone();
                            editor.update(cx, |e, cx| e.set_code_language(lang, cx));
                        }
                        Document::focus(&doc, window, cx);
                    }
                    cx.notify();
                }));
                this.lang_picker = Some(picker);
                cx.notify();
            }))
            .child(label)
            .child(Icon::new(IconName::ChevronDown).size(px(11.)));
        let mut out = vec![deferred(anchored().anchor(Anchor::TopRight).position(at).child(button)).with_priority(1).into_any_element()];
        if let Some(picker) = self.lang_picker.clone() {
            let below = point(block.bounds.right() - px(6.), block.bounds.top() + px(30.));
            out.push(deferred(anchored().anchor(Anchor::TopRight).position(below).snap_to_window_with_margin(px(8.)).child(picker)).with_priority(2).into_any_element());
        }
        out
    }

    // ---- links --------------------------------------------------------------

    /// ⌘-click on a link in `doc`: web pages in the browser, other notes as
    /// tabs (at their `#heading`), other files with their app, folders in
    /// Finder.
    fn follow_link(&mut self, doc: Entity<Document>, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        use note_core::links::{Target, resolve};
        let dir = doc.read(cx).path.as_deref().and_then(Path::parent).map(Path::to_path_buf);
        // `[[note]]`, `[[note#Heading]]`, `[[note|text]]`.
        if let Some(inner) = url.strip_prefix("wiki:") {
            let Some((_, link)) = note_core::links::wiki_links(&format!("[[{inner}]]")).into_iter().next() else { return };
            if link.target.is_empty() {
                if let Some(heading) = link.heading {
                    self.go_to_heading(&doc, &heading, window, cx);
                }
                return;
            }
            let root = self.tree.as_ref().map(|t| t.root.clone());
            match note_core::links::find_note(&link.target, dir.as_deref(), root.as_deref()) {
                Some(path) => {
                    self.open_path(path, window, cx);
                    if let (Some(heading), Some(opened)) = (link.heading, self.active_doc().cloned()) {
                        self.go_to_heading(&opened, &heading, window, cx);
                    }
                }
                // No such note yet: make it next to this one, as wiki apps do.
                None => match dir.as_deref().map(|d| note_core::links::new_note_path(d, &link.target)) {
                    Some(Ok(path)) => {
                        self.open_path(path, window, cx);
                        self.status = tf("status.wiki_created", &[("name", &link.target)]).into();
                        cx.notify();
                    }
                    Some(Err(e)) => {
                        self.status = tf("status.open_failed", &[("error", &e)]).into();
                        cx.notify();
                    }
                    None => {
                        self.status = tf("status.wiki_missing", &[("name", &link.target)]).into();
                        cx.notify();
                    }
                },
            }
            return;
        }
        match resolve(url, dir.as_deref()) {
            Target::Web(url) => cx.open_url(&url),
            // A footnote mark: its note.
            Target::Heading(heading) if url.starts_with("#fn-") => {
                let label = &url["#fn-".len()..];
                let found = doc.update(cx, |d, cx| d.editor.update(cx, |e, cx| e.select_footnote(label, cx)));
                if !found {
                    self.go_to_heading(&doc, &heading, window, cx);
                }
            }
            Target::Heading(heading) => self.go_to_heading(&doc, &heading, window, cx),
            Target::File { path, .. } if path.is_relative() => {
                self.status = tf("status.link_unsaved", &[("url", &url)]).into();
            }
            Target::File { path, .. } if !path.exists() => {
                self.status = tf("status.link_missing", &[("path", &tilde(&path))]).into();
            }
            Target::File { path, .. } if path.is_dir() => cx.open_with_system(&path),
            Target::File { path, heading } => {
                let text = std::fs::read(&path)
                    .map(|bytes| !matches!(note_core::filekind::classify(&path, bytes), note_core::filekind::FileKind::Binary))
                    .unwrap_or(false);
                if !text {
                    cx.open_with_system(&path);
                } else {
                    self.open_path(path.clone(), window, cx);
                    let opened = self.active_doc().filter(|d| d.read(cx).path.as_deref() == std::fs::canonicalize(&path).ok().as_deref()).cloned();
                    if let (Some(heading), Some(opened)) = (heading, opened) {
                        // The new tab lays out first.
                        cx.on_next_frame(window, move |this, window, cx| this.go_to_heading(&opened, &heading, window, cx));
                    }
                }
            }
        }
        cx.notify();
    }

    /// The link at the caret, as ⌘-click would follow it (⌘↩).
    fn on_open_link(&mut self, _: &OpenLink, window: &mut Window, cx: &mut Context<Self>) {
        if self.caret_elsewhere(window, cx) {
            return;
        }
        let Some(doc) = self.active_doc().cloned() else { return };
        if doc.read(cx).is_source_mode() {
            return;
        }
        match doc.read(cx).editor.read(cx).link_at_caret() {
            Some(url) => self.follow_link(doc, &url, window, cx),
            None => {
                self.status = t("status.no_link").into();
                cx.notify();
            }
        }
    }

    /// Put the caret on the heading `#anchor` names.
    fn go_to_heading(&mut self, doc: &Entity<Document>, anchor: &str, window: &mut Window, cx: &mut Context<Self>) {
        let found = doc
            .read(cx)
            .headings(cx)
            .into_iter()
            .find(|(_, _, text)| note_core::links::is_heading(anchor, text));
        match found {
            Some((leaf, _, _)) => {
                doc.update(cx, |doc, cx| doc.set_caret(note_core::session::Caret { leaf, offset: 0 }, true, window, cx));
                Document::focus(doc, window, cx);
            }
            None => self.status = tf("status.heading_missing", &[("heading", &anchor)]).into(),
        }
        cx.notify();
    }

    // ---- export -------------------------------------------------------------

    /// The active document's Markdown and how to export it.
    fn export_input(&self, cx: &App) -> Option<(String, note_export::Options)> {
        Some(export_input(self.active_doc()?.read(cx), cx))
    }

    fn export(&mut self, format: ExportFormat, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(format, ExportFormat::Pandoc(_)) && note_export::pandoc::find().is_none() {
            self.offer_pandoc(Some(format), window, cx);
            return;
        }
        let Some((markdown, options)) = self.export_input(cx) else { return };
        let title = options.title.clone();
        let dir = options
            .base_dir
            .clone()
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_default();
        let name = match format {
            ExportFormat::Slides => format!("{title} ({}).pdf", t("present.file_suffix")),
            _ => format!("{title}.{}", format.extension()),
        };
        let target = cx.prompt_for_new_path(&dir, Some(&name));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(target))) = target.await else { return };
            let _ = this.update(cx, |this, cx| {
                this.status = tf("status.exporting", &[("format", &format.label())]).into();
                cx.notify();
            });
            let result = cx
                .background_spawn(async move {
                    let bytes = match format {
                        ExportFormat::Html => Ok(note_export::to_html(&markdown, &options).into_bytes()),
                        ExportFormat::Docx => note_export::to_docx(&markdown, &options),
                        ExportFormat::Pdf => note_export::to_pdf(&markdown, &options),
                        ExportFormat::Slides => note_export::slides::to_pdf(&markdown, &options),
                        ExportFormat::Pandoc(to) => note_export::pandoc::convert(&markdown, &options, to),
                    }?;
                    note_core::fsio::write_atomic(&target, &bytes).map_err(|e| e.to_string())?;
                    Ok::<PathBuf, String>(target)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(target) => {
                        let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        tf("status.exported", &[("name", &name)]).into()
                    }
                    Err(e) => tf("status.export_failed", &[("error", &e)]).into(),
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// File → Print: the document typeset as for PDF export, then the
    /// system print panel.
    fn on_print(&mut self, _: &Print, window: &mut Window, cx: &mut Context<Self>) {
        let Some((markdown, options)) = self.export_input(cx) else { return };
        let title = options.title.clone();
        self.status = t("status.preparing_print").into();
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let pdf = cx
                .background_spawn(async move { note_export::to_pdf(&markdown, &options) })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                let result = pdf.and_then(|pdf| crate::print::print_pdf(&pdf, &title, window, cx));
                this.status = match result {
                    Ok(()) => SharedString::default(),
                    Err(e) => tf("status.print_failed", &[("error", &e)]).into(),
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Pandoc is missing: offer to download it, then go on with `then`.
    fn offer_pandoc(&mut self, then: Option<ExportFormat>, window: &mut Window, cx: &mut Context<Self>) {
        let answer = window.prompt(
            PromptLevel::Info,
            t("dialog.pandoc"),
            Some(t("dialog.pandoc.detail")),
            &[t("dialog.pandoc.download"), t("dialog.cancel")],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let _ = this.update_in(cx, |this, window, cx| this.install_pandoc(then, window, cx));
        })
        .detach();
    }

    /// Download Pandoc into the app's folder, showing progress in the status
    /// bar; then export as `then`, if given.
    fn install_pandoc(&mut self, then: Option<ExportFormat>, window: &mut Window, cx: &mut Context<Self>) {
        self.status = t("status.pandoc_downloading").into();
        cx.notify();
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<u64>();
        let task = cx.background_spawn(async move { crate::pandoc_setup::install(move |mb| { let _ = tx.unbounded_send(mb); }) });
        cx.spawn_in(window, async move |this, cx| {
            let progress = async {
                while let Some(mb) = rx.next().await {
                    let _ = this.update(cx, |this, cx| {
                        this.status = tf("status.pandoc_progress", &[("mb", &mb)]).into();
                        cx.notify();
                    });
                }
            };
            let (result, _) = futures::join!(task, progress);
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok(_) => {
                        this.status = t("status.pandoc_ready").into();
                        if let Some(format) = then {
                            this.export(format, window, cx);
                        }
                    }
                    Err(e) => this.status = tf("status.pandoc_failed", &[("error", &e)]).into(),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Share the document's file (saved first) through the system picker:
    /// AirDrop, Messages, Mail…. An untitled one goes as a temporary file.
    fn on_share(&mut self, _: &Share, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        let (path, dirty, source) = {
            let d = doc.read(cx);
            (d.path.clone(), d.is_dirty(), d.source(cx))
        };
        let file = match path {
            Some(path) => {
                if dirty && let Err(e) = doc.update(cx, |d, cx| d.save_to(path.clone(), cx)) {
                    self.status = tf("status.save_failed", &[("error", &e)]).into();
                    cx.notify();
                    return;
                }
                path
            }
            None => {
                let dir = std::env::temp_dir().join("washi-share");
                let file = dir.join(suggested_name(&source));
                let written = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, &source));
                if let Err(e) = written {
                    self.status = tf("status.save_failed", &[("error", &e)]).into();
                    cx.notify();
                    return;
                }
                file
            }
        };
        // Under the share button: first of the five at the top bar's right.
        let width = window.viewport_size().width;
        let x = width - px(8.) - px(28.) * 5. - px(2.) * 4.;
        let anchor = Bounds::new(point(x, px(6.)), size(px(28.), px(28.)));
        crate::share::share_file(&file, anchor, window);
        self.flush(cx);
        cx.notify();
    }

    fn on_export_html(&mut self, _: &ExportHtml, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Html, window, cx);
    }
    fn on_export_docx(&mut self, _: &ExportDocx, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Docx, window, cx);
    }
    fn on_export_pdf(&mut self, _: &ExportPdf, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Pdf, window, cx);
    }
    fn on_export_epub(&mut self, _: &ExportEpub, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Pandoc("epub"), window, cx);
    }
    fn on_export_latex(&mut self, _: &ExportLatex, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Pandoc("latex"), window, cx);
    }
    fn on_export_odt(&mut self, _: &ExportOdt, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Pandoc("odt"), window, cx);
    }
    fn on_export_rtf(&mut self, _: &ExportRtf, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Pandoc("rtf"), window, cx);
    }
    fn on_export_slides(&mut self, _: &ExportSlides, window: &mut Window, cx: &mut Context<Self>) {
        self.export(ExportFormat::Slides, window, cx);
    }

    fn on_new_presentation(&mut self, _: &NewPresentation, window: &mut Window, cx: &mut Context<Self>) {
        self.new_tab_with(&crate::presenter::snippets::deck(), window, cx);
    }

    /// Put a slide layout (or a speaker note) at the caret.
    fn insert_slide(&mut self, layout: crate::presenter::snippets::Layout, window: &mut Window, cx: &mut Context<Self>) {
        if self.caret_elsewhere(window, cx) {
            return;
        }
        let Some(doc) = self.active_doc().cloned() else { return };
        if doc.read(cx).is_source_mode() {
            self.status = t("status.slide_wysiwyg").into();
            cx.notify();
            return;
        }
        let markdown = layout.markdown();
        let editor = doc.read(cx).editor.clone();
        editor.update(cx, |state, cx| state.insert_markdown_blocks(&markdown, cx));
        Document::focus(&doc, window, cx);
    }

    /// Show the document as slides, full screen on this window's display.
    fn on_present(&mut self, _: &Present, window: &mut Window, cx: &mut Context<Self>) {
        let Some((markdown, options)) = self.export_input(cx) else { return };
        let display = window.display(cx);
        self.status = t("status.preparing_slides").into();
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let deck = cx
                .background_spawn(async move { note_export::slides::compile(&markdown, &options) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match deck {
                    Ok(deck) => {
                        this.status = SharedString::default();
                        crate::presenter::Presenter::open(deck, display, cx);
                    }
                    Err(e) => this.status = tf("status.slides_failed", &[("error", &e)]).into(),
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ---- edit and format -----------------------------------------------------

    /// The caret is in a text field other than the document (the
    /// assistant's chat, the link panel, the commit message…): document
    /// commands from the menu or a shortcut must leave the document alone.
    fn caret_elsewhere(&self, window: &Window, cx: &App) -> bool {
        !self.active_doc().is_some_and(|doc| doc.read(cx).has_focus(window, cx))
            && window.is_action_available(&gpui_kit::component::input::Paste, cx)
    }

    /// Send an edit command to whichever editor the active tab shows.
    ///
    /// Edit commands follow the caret: with it in another text field (the
    /// assistant's chat, the link panel, the commit message…), `source` (a
    /// text field's own action) goes there and the document is left alone.
    fn forward(&mut self, wysiwyg: &str, source: Box<dyn Action>, window: &mut Window, cx: &mut Context<Self>) {
        if self.caret_elsewhere(window, cx) && window.is_action_available(source.as_ref(), cx) {
            window.dispatch_action(source, cx);
            return;
        }
        let Some(doc) = self.active_doc().cloned() else { return };
        Document::focus(&doc, window, cx);
        if doc.read(cx).is_source_mode() {
            window.dispatch_action(source, cx);
        } else if let Ok(action) = cx.build_action(wysiwyg, None) {
            window.dispatch_action(action, cx);
        }
    }

    fn on_undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::Undo", Box::new(gpui_kit::component::input::Undo), window, cx);
    }
    fn on_redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::Redo", Box::new(gpui_kit::component::input::Redo), window, cx);
    }
    fn on_cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::Cut", Box::new(gpui_kit::component::input::Cut), window, cx);
    }
    fn on_copy(&mut self, _: &Copy, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::Copy", Box::new(gpui_kit::component::input::Copy), window, cx);
    }
    fn on_paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::Paste", Box::new(gpui_kit::component::input::Paste), window, cx);
    }
    fn on_paste_plain(&mut self, _: &PastePlain, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::PastePlain", Box::new(gpui_kit::component::input::Paste), window, cx);
    }
    fn on_select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.forward("block_editor::SelectAll", Box::new(gpui_kit::component::input::SelectAll), window, cx);
    }

    /// Run a formatting command in the active WYSIWYG editor.
    fn format(&mut self, command: markdown_editor::EditorCommand, window: &mut Window, cx: &mut Context<Self>) {
        if self.caret_elsewhere(window, cx) {
            return;
        }
        let Some(doc) = self.active_doc().cloned() else { return };
        if doc.read(cx).is_source_mode() {
            self.status = t("status.format_in_source").into();
            cx.notify();
            return;
        }
        let editor = doc.read(cx).editor.clone();
        let result = editor.update(cx, |state, cx| state.run(command, cx));
        if let Err(e) = result {
            self.status = tf("status.failed", &[("error", &format!("{e:?}"))]).into();
            cx.notify();
        }
        Document::focus(&doc, window, cx);
    }

    fn on_heading(&mut self, level: u8, window: &mut Window, cx: &mut Context<Self>) {
        use markdown_editor::{BlockKind, EditorCommand};
        self.format(EditorCommand::SetBlockKind(BlockKind::Heading { level }), window, cx);
    }

    fn register_format_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        use markdown_editor::{BlockKind, EditorCommand, MarkKind};
        root.on_action(cx.listener(|this, _: &Heading1, w, cx| this.on_heading(1, w, cx)))
            .on_action(cx.listener(|this, _: &Heading2, w, cx| this.on_heading(2, w, cx)))
            .on_action(cx.listener(|this, _: &Heading3, w, cx| this.on_heading(3, w, cx)))
            .on_action(cx.listener(|this, _: &Heading4, w, cx| this.on_heading(4, w, cx)))
            .on_action(cx.listener(|this, _: &Heading5, w, cx| this.on_heading(5, w, cx)))
            .on_action(cx.listener(|this, _: &Heading6, w, cx| this.on_heading(6, w, cx)))
            .on_action(cx.listener(|this, _: &Quote, w, cx| this.format(EditorCommand::ToggleBlockquote, w, cx)))
            .on_action(cx.listener(|this, _: &BulletList, w, cx| {
                this.format(EditorCommand::ToggleList { ordered: false }, w, cx)
            }))
            .on_action(cx.listener(|this, _: &NumberedList, w, cx| {
                this.format(EditorCommand::ToggleList { ordered: true }, w, cx)
            }))
            .on_action(cx.listener(|this, _: &TaskList, w, cx| this.format(EditorCommand::ToggleTask, w, cx)))
            .on_action(cx.listener(|this, _: &CodeBlock, w, cx| {
                this.format(EditorCommand::SetCodeBlock { lang: None }, w, cx)
            }))
            .on_action(cx.listener(|this, _: &MathBlock, w, cx| {
                this.format(
                    EditorCommand::SetCodeBlock { lang: Some(markdown_editor::preview::MATH_LANG.into()) },
                    w,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &InsertTable, w, cx| {
                this.format(EditorCommand::InsertTable { rows: 3, cols: 3 }, w, cx)
            }))
            .on_action(cx.listener(|this, _: &HorizontalRule, w, cx| {
                this.format(EditorCommand::InsertBlock(BlockKind::HorizontalRule), w, cx)
            }))
            .on_action(cx.listener(|this, _: &Strikethrough, w, cx| {
                this.format(EditorCommand::ToggleMark(MarkKind::Strikethrough), w, cx)
            }))
            .on_action(cx.listener(|this, _: &Highlight, w, cx| {
                this.format(EditorCommand::ToggleMark(MarkKind::Highlight), w, cx)
            }))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_redo))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_paste_plain))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_export_html))
            .on_action(cx.listener(Self::on_export_docx))
            .on_action(cx.listener(Self::on_export_pdf))
            .on_action(cx.listener(Self::on_share))
            .on_action(cx.listener(Self::on_export_slides))
            .on_action(cx.listener(Self::on_present))
            .on_action(cx.listener(Self::on_close_other_tabs))
            .on_action(cx.listener(Self::on_open_link))
            .on_action(cx.listener(Self::on_close_tabs_right))
            .on_action(cx.listener(Self::on_close_tabs_left))
            .on_action(cx.listener(Self::on_close_all_tabs))
            .on_action(cx.listener(Self::on_new_presentation))
            .on_action(cx.listener(|this, _: &SlideTitle, window, cx| this.insert_slide(Layout::Title, window, cx)))
            .on_action(cx.listener(|this, _: &SlideBullets, window, cx| this.insert_slide(Layout::Bullets, window, cx)))
            .on_action(cx.listener(|this, _: &SlideColumns, window, cx| this.insert_slide(Layout::Columns, window, cx)))
            .on_action(cx.listener(|this, _: &SlidePictureLeft, window, cx| this.insert_slide(Layout::PictureLeft, window, cx)))
            .on_action(cx.listener(|this, _: &SlidePictureRight, window, cx| this.insert_slide(Layout::PictureRight, window, cx)))
            .on_action(cx.listener(|this, _: &SlideSection, window, cx| this.insert_slide(Layout::Section, window, cx)))
            .on_action(cx.listener(|this, _: &SlideNotes, window, cx| this.insert_slide(Layout::Notes, window, cx)))
    }

    fn on_toggle_typewriter(&mut self, _: &ToggleTypewriter, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.typewriter = !self.ui.typewriter;
        if self.ui.typewriter
            && let Some(doc) = self.active_doc().map(|d| d.downgrade())
        {
            window.on_next_frame(move |_, cx| {
                if let Some(doc) = doc.upgrade() {
                    doc.read(cx).center_caret(cx);
                }
            });
        }
        self.schedule_flush(cx);
        cx.notify();
    }

    /// Esc in the page leaves typewriter mode, unless something is open
    /// that Esc closes.
    fn on_exit_typewriter(&mut self, _: &ExitTypewriter, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ui.typewriter || self.completion.is_some() || self.page_menu.is_some() {
            cx.propagate();
            return;
        }
        self.on_toggle_typewriter(&ToggleTypewriter, window, cx);
    }

    fn on_toggle_focus_mode(&mut self, _: &ToggleFocusMode, _: &mut Window, cx: &mut Context<Self>) {
        self.ui.focus_mode = !self.ui.focus_mode;
        self.schedule_flush(cx);
        cx.notify();
    }

    // ---- rendering --------------------------------------------------------

    /// Empty top-bar space that drags the window (the system title bar is
    /// hidden) and zooms it on double click, as the system one does.
    fn drag_area(&self, id: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(id)
            .h_full()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.drag_window = true))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drag_window = false))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, _| {
                if event.pressed_button == Some(MouseButton::Left) && this.drag_window {
                    this.drag_window = false;
                    window.start_window_move();
                } else if event.pressed_button != Some(MouseButton::Left) {
                    this.drag_window = false;
                }
            }))
            .on_click(|event, window, _| {
                if event.click_count() >= 2 {
                    window.titlebar_double_click();
                }
            })
            // Where Washi draws the frame, the title bar's menu is ours to open.
            .on_mouse_down(MouseButton::Right, |event, window, _| {
                if crate::decorations::client_decorated(window) {
                    window.show_window_menu(event.position);
                }
            })
    }

    /// The window's top bar: traffic lights, sidebar toggle, tabs, and the
    /// view buttons on the right.
    fn render_title_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        // Elsewhere the system draws the title bar (and its buttons) above ours.
        let lights = if window.is_fullscreen() || !cfg!(target_os = "macos") { px(8.) } else { TRAFFIC_LIGHTS_WIDTH };
        let source = self.active_doc().is_some_and(|d| d.read(cx).is_source_mode());

        let mut tabs = div()
            .id("tabs")
            .flex()
            .row_dir()
            .items_center()
            .gap(px(2.))
            .min_w_0()
            .overflow_x_scroll();
        let this = cx.entity().downgrade();
        let count = self.docs.len();
        let current = self.active;
        let beside_tab = match &self.beside {
            Some(Beside::Tab { other, .. }) => Some(other.clone()),
            _ => None,
        };
        for (ix, entity) in self.docs.iter().enumerate() {
            let doc = entity.read(cx);
            let active = ix == self.active;
            // The tab shown in the other pane of the split.
            let beside = beside_tab.as_ref() == Some(entity);
            let dirty = doc.is_dirty();
            // Dirty: a dot that turns into the close button on hover.
            let close = div()
                .id(("close", ix))
                .relative()
                .flex_none()
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(theme.muted_foreground)
                .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .tooltip(tip(t("menu.file.close_tab"), (active).then(|| Box::new(CloseTab) as Box<dyn Action>)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close_tab_at(ix, window, cx);
                }))
                .when(dirty, |d| {
                    d.child(
                        div()
                            .size(px(7.))
                            .rounded_full()
                            .bg(theme.muted_foreground)
                            .group_hover("tab", |s| s.invisible()),
                    )
                })
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(dirty || !active, |d| d.invisible())
                        .group_hover("tab", |s| s.visible())
                        .child(Icon::new(IconName::X).size(px(12.))),
                );
            tabs = tabs.child(
                div()
                    .id(("tab", ix))
                    .group("tab")
                    .flex()
                    .row_dir()
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .h(px(28.))
                    .pad_s(px(11.))
                    .pad_e(px(6.))
                    .max_w(px(220.))
                    .rounded(px(7.))
                    .text_size(px(13.))
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(theme.tab_active).text_color(theme.tab_active_foreground).shadow_xs()
                    })
                    .when(!active, |d| {
                        d.text_color(theme.tab_foreground)
                            .hover(|s| s.bg(theme.secondary).text_color(theme.foreground))
                    })
                    .when(beside, |d| d.bg(theme.secondary).text_color(theme.foreground))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| this.activate(ix, window, cx)),
                    )
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(move |this, _, window, cx| this.close_tab_at(ix, window, cx)),
                    )
                    .when_some(doc.path.as_deref().map(tilde), |d, path| d.tooltip(tip(path, None)))
                    .child(div().truncate().child(doc.title()))
                    .child(close)
                    .context_menu({
                        let this = this.clone();
                        move |menu, _, _| tab_menu(menu, &this, ix, count, current)
                    }),
            );
        }
        tabs = tabs.child(
            icon_button("new-tab", IconName::Plus, false, &theme)
                .tooltip(tip(t("menu.file.new_tab"), Some(Box::new(NewFile))))
                .on_click(cx.listener(|this, _, window, cx| this.new_tab(window, cx))),
        );

        // The traffic lights stay on the left in every language (macOS
        // draws them there); the rest of the bar mirrors right to left.
        let bar = div()
            .flex()
            .row_dir()
            .flex_1()
            .min_w_0()
            .items_center()
            .h_full()
            .when(!cfg!(target_os = "macos"), |d| d.child(self.render_app_menu(cx)))
            .child(
                icon_button(
                    "toggle-sidebar",
                    if washi_shared::direction::rtl() { IconName::PanelRight } else { IconName::PanelLeft },
                    self.ui.sidebar_visible,
                    &theme,
                )
                    .margin_e(px(6.))
                    .tooltip(tip(t("menu.view.toggle_sidebar"), Some(Box::new(ToggleSidebar))))
                    .on_click(cx.listener(|this, _, window, cx| this.on_toggle_sidebar(&ToggleSidebar, window, cx))),
            )
            .child(tabs)
            .child(self.drag_area("drag-space", cx).flex_1().min_w(px(24.)))
            .child(
                div()
                    .flex()
                    .row_dir()
                    .flex_none()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        icon_button("present", IconName::Play, false, &theme)
                            .tooltip(tip(t("menu.view.present"), Some(Box::new(Present))))
                            .on_click(cx.listener(|this, _, window, cx| this.on_present(&Present, window, cx))),
                    )
                    .when(crate::share::AVAILABLE, |d| {
                        d.child(
                            icon_button("share", IconName::Share, false, &theme)
                                .tooltip(tip(t("menu.file.share"), Some(Box::new(Share))))
                                .on_click(cx.listener(|this, _, window, cx| this.on_share(&Share, window, cx))),
                        )
                    })
                    .child(
                        icon_button("toggle-source", IconName::Code, source, &theme)
                            .tooltip(tip(t("menu.view.source_mode"), Some(Box::new(ToggleSource))))
                            .on_click(cx.listener(|this, _, window, cx| this.on_toggle_source(&ToggleSource, window, cx))),
                    )
                    .child(
                        icon_button("toggle-typewriter", IconName::Focus, false, &theme)
                            .tooltip(tip(t("menu.view.typewriter_mode"), Some(Box::new(ToggleTypewriter))))
                            .on_click(cx.listener(
                            |this, _, window, cx| this.on_toggle_typewriter(&ToggleTypewriter, window, cx),
                        )),
                    )
                    .child(
                        icon_button(
                            "toggle-theme",
                            if theme.is_dark() { IconName::Sun } else { IconName::Moon },
                            false,
                            &theme,
                        )
                        .tooltip(tip(t("menu.view.toggle_theme"), Some(Box::new(ToggleTheme))))
                        .on_click(cx.listener(|this, _, window, cx| this.on_toggle_theme(&ToggleTheme, window, cx))),
                    )
                    .child(
                        icon_button("toggle-assistant", IconName::Sparkles, self.ui.assistant_visible, &theme)
                            .tooltip(tip(t("menu.view.assistant"), Some(Box::new(ToggleAssistant))))
                            .on_click(cx.listener(|this, _, window, cx| this.on_toggle_assistant(&ToggleAssistant, window, cx))),
                    ),
            )
            .children(self.window_buttons(window, cx));
        div()
            .id("title-bar")
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .h(TITLE_BAR_HEIGHT)
            .pr(px(8.))
            .bg(theme.title_bar)
            .child(self.drag_area("drag-lights", cx).w(lights).flex_none())
            .child(bar)
            .into_any_element()
    }

    /// Washi's own window buttons, where it draws the frame. Close works as
    /// when the system closes the window (the last one quits).
    fn window_buttons(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let this = cx.entity().downgrade();
        crate::decorations::window_buttons(window, cx, move |window, cx| {
            let _ = this.update(cx, |this, cx| this.on_close_window(&CloseWindow, window, cx));
        })
    }

    /// Typewriter mode's only chrome: a strip to drag the window by, with
    /// faint buttons that come up under the mouse. One leaves the mode
    /// (F9 may be out of reach); without a menu bar there are also ☰ and,
    /// where Washi draws the frame, the window buttons.
    fn render_zen_strip(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let lights = if window.is_fullscreen() || !cfg!(target_os = "macos") { px(8.) } else { TRAFFIC_LIGHTS_WIDTH };
        let faint = |d: Div| d.flex().flex_row().flex_none().items_center().opacity(0.35).group_hover("zen-strip", |s| s.opacity(1.));
        let exit = icon_button("exit-typewriter", IconName::Minimize, false, &theme)
            .size(px(24.))
            .tooltip(tip(t("menu.view.exit_typewriter"), Some(Box::new(ToggleTypewriter))))
            .on_click(cx.listener(|this, _, window, cx| this.on_toggle_typewriter(&ToggleTypewriter, window, cx)));
        // As in the title bar: the traffic lights' place stays on the left,
        // the rest mirrors right to left.
        let bar = div()
            .flex()
            .row_dir()
            .flex_1()
            .min_w_0()
            .items_center()
            .h_full()
            .when(!cfg!(target_os = "macos"), |d| d.child(faint(div()).child(self.render_app_menu(cx))))
            .child(self.drag_area("drag-zen", cx).flex_1())
            .child(faint(div()).child(exit).children(self.window_buttons(window, cx)));
        div()
            .id("zen-strip")
            .group("zen-strip")
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .w_full()
            .h(px(28.))
            .pr(px(6.))
            .bg(theme.background)
            .child(self.drag_area("drag-zen-start", cx).w(lights).flex_none())
            .child(bar)
            .into_any_element()
    }

    /// Windows and Linux have no menu bar: there the app's menus open from
    /// ☰ at the start of the title bar.
    fn render_app_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // Commands go where the caret is: the document's editor (the
        // workspace's own commands reach the workspace from there too).
        let target = self.active_doc().map(|doc| doc.read(cx).focus_handle(cx));
        let anchor = if washi_shared::direction::rtl() { Anchor::TopRight } else { Anchor::TopLeft };
        Button::new("app-menu")
            .icon(Icon::new(IconName::Menu).size(px(16.)))
            .ghost()
            .margin_e(px(2.))
            .dropdown_menu_with_anchor(anchor, move |menu, window, cx| {
                let menus = cx.get_menus().unwrap_or_default();
                let menu = match &target {
                    Some(target) => menu.action_context(target.clone()),
                    None => menu,
                };
                app_menu(menu, &menus, window, cx)
            })
    }

    fn render_conflict(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let doc = self.active_doc()?.clone();
        let conflict = doc.read(cx).conflict.clone()?;
        let theme = cx.theme().clone();
        let message = match conflict {
            Conflict::Changed(_) => t("conflict.changed"),
            Conflict::Deleted => t("conflict.deleted"),
        };
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .px(rems(0.6))
                .py(rems(0.15))
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .cursor_pointer()
                .hover(|s| s.bg(theme.secondary_hover))
                .child(label)
        };
        let d1 = doc.clone();
        let d2 = doc.clone();
        let mut row = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(rems(0.75))
            .px(rems(1.))
            .py(rems(0.4))
            .text_sm()
            .bg(theme.warning.opacity(0.15))
            .border_b_1()
            .border_color(theme.border)
            .child(div().flex_1().child(message));
        if matches!(conflict, Conflict::Changed(_)) {
            row = row.child(button("take-disk", t("conflict.load_disk")).on_click(cx.listener(
                move |_, _, window, cx| d1.update(cx, |d, cx| d.take_disk_version(window, cx)),
            )));
        }
        Some(
            row.child(
                button("keep-mine", t("conflict.keep_mine"))
                    .on_click(cx.listener(move |_, _, _, cx| d2.update(cx, |d, cx| d.keep_mine(cx)))),
            )
            .into_any_element(),
        )
    }

    /// "Make Washi the default app for Markdown files?" until it is, or
    /// until "Not Now".
    fn render_default_app_offer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let state = crate::default_app::get(cx);
        if state.is_default != Some(false) || !crate::appearance::AppSettings::get(cx).offer_default_app {
            return None;
        }
        let theme = cx.theme().clone();
        let message: String = match &state.error {
            Some(e) => tf("default_app.failed", &[("error", e)]),
            None => t("default_app.offer").to_string(),
        };
        let busy = state.busy;
        let button = |id: &'static str, label: &'static str, primary: bool| {
            div()
                .id(id)
                .px(rems(0.6))
                .py(rems(0.15))
                .rounded_md()
                .border_1()
                .border_color(if primary { theme.primary } else { theme.border })
                .when(primary, |d| d.bg(theme.primary).text_color(theme.primary_foreground))
                .when(!primary, |d| d.bg(theme.background))
                .when(busy, |d| d.opacity(0.5))
                .when(!busy, |d| d.cursor_pointer().hover(|s| s.opacity(0.85)))
                .child(label)
        };
        Some(
            div()
                .flex()
                .row_dir()
                .items_center()
                .gap(rems(0.75))
                .px(rems(1.))
                .py(rems(0.4))
                .text_sm()
                .bg(theme.secondary)
                .border_b_1()
                .border_color(theme.border)
                .child(div().flex_1().min_w_0().child(message))
                .child(
                    button("default-app-make", t("default_app.make"), true)
                        .on_click(|_, _, cx| crate::default_app::make_default(cx)),
                )
                .child(button("default-app-later", t("default_app.later"), false).on_click(|_, _, cx| {
                    crate::appearance::AppSettings::update(cx, |s| s.offer_default_app = false)
                }))
                .into_any_element(),
        )
    }

    fn render_sidebar(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let tab = match self.ui.sidebar_tab.as_str() {
            "outline" => SidebarTab::Outline,
            "search" => SidebarTab::Search,
            _ => SidebarTab::Files,
        };
        let switch = |id: &'static str, label: &'static str, on: bool| {
            div()
                .id(id)
                .flex_1()
                .text_center()
                .py(px(3.))
                .rounded(px(6.))
                .cursor_pointer()
                .when(on, |d| d.bg(theme.tab_active).text_color(theme.foreground).shadow_xs())
                .when(!on, |d| d.text_color(theme.muted_foreground).hover(|s| s.text_color(theme.foreground)))
                .child(label)
        };
        let header = div()
            .flex()
            .row_dir()
            .gap(px(2.))
            .mx(px(10.))
            .mt(px(6.))
            .mb(px(8.))
            .p(px(2.))
            .rounded(px(8.))
            .bg(theme.tab_bar_segmented)
            .text_size(px(12.))
            .child(switch("sb-files", t("menu.view.files"), tab == SidebarTab::Files).on_click(cx.listener(
                |this, _, window, cx| this.on_show_files(&ShowFiles, window, cx),
            )))
            .child(switch("sb-outline", t("menu.view.outline"), tab == SidebarTab::Outline).on_click(
                cx.listener(|this, _, window, cx| this.on_show_outline(&ShowOutline, window, cx)),
            ))
            .child(switch("sb-search", t("sidebar.search"), tab == SidebarTab::Search).on_click(
                cx.listener(|this, _, window, cx| this.on_search_folder(&SearchFolder, window, cx)),
            ));
        let body = match tab {
            SidebarTab::Files => self.render_files(cx),
            SidebarTab::Outline => self.render_outline(cx),
            SidebarTab::Search => self.folder_search.clone().into_any_element(),
        };
        let handle = self.resize_handle(Panel::Sidebar, cx).end_0();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(width))
            .h_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(header)
            .child(body)
            .child(handle)
            .into_any_element()
    }

    fn render_files(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let active_path = self.active_doc().and_then(|d| d.read(cx).path.clone());
        let Some(tree) = self.tree.as_mut() else {
            return div()
                .id("files")
                .flex_1()
                .px(px(18.))
                .py(px(6.))
                .text_size(px(13.))
                .text_color(theme.muted_foreground)
                .child(t("sidebar.no_folder"))
                .child(
                    div()
                        .id("open-folder")
                        .mt(px(8.))
                        .text_color(theme.link)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| this.on_open_folder(&OpenFolder, window, cx)))
                        .child(t("sidebar.open_folder")),
                )
                .child(
                    div()
                        .id("clone-repository")
                        .mt(px(6.))
                        .text_color(theme.link)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| this.on_clone_repository(&CloneRepository, window, cx)))
                        .child(t("menu.file.clone_repo")),
                )
                .into_any_element();
        };
        let root_name = tree.root_name();
        let rows = tree.rows();
        let this = cx.entity().downgrade();
        let mut list = div()
            .id("files")
            .flex_1()
            .overflow_y_scroll()
            .px(px(6.))
            .pb(px(12.))
            .text_size(px(13.))
            .child(
                div()
                    .id("folder-header")
                    .group("folder-header")
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(4.))
                    .px(px(8.))
                    .pt(px(2.))
                    .pb(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.muted_foreground)
                            .truncate()
                            .child(root_name.to_uppercase()),
                    )
                    // Close the folder: shown on hover, like a tab's ×.
                    .child(
                        div()
                            .id("close-folder")
                            .flex_none()
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .invisible()
                            .group_hover("folder-header", |s| s.visible())
                            .text_color(theme.muted_foreground)
                            .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
                            .tooltip(tip(t("menu.file.close_folder"), Some(Box::new(CloseFolder))))
                            .on_click(cx.listener(|this, _, _, cx| this.close_folder(cx)))
                            .child(Icon::new(IconName::X).size(px(11.))),
                    ),
            );
        for (ix, row) in rows.into_iter().enumerate() {
            let selected = active_path.as_deref() == Some(row.entry.path.as_path());
            let path = row.entry.path.clone();
            let menu = {
                let this = this.clone();
                let path = path.clone();
                move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
                    let this = this.clone();
                    let path = path.clone();
                    menu.item(PopupMenuItem::new(t("menu.files.open_in_new_window")).on_click(move |_, window, cx| {
                        let _ = this.update(cx, |this, cx| this.open_in_new_window(path.clone(), window, cx));
                    }))
                }
            };
            let is_dir = row.entry.is_dir;
            let marker = {
                let git = self.git.read(cx);
                if is_dir {
                    git.dir_has_changes(&path, cx).then(|| {
                        div().flex_none().size(px(6.)).rounded_full().bg(theme.warning).into_any_element()
                    })
                } else {
                    git.marker_of(&path, cx).map(|(letter, color)| {
                        div()
                            .flex_none()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color)
                            .child(letter)
                            .into_any_element()
                    })
                }
            };
            let icon = match (is_dir, row.expanded) {
                (true, true) => IconName::ChevronDown,
                (true, false) => forward_chevron(),
                (false, _) => IconName::FileText,
            };
            list = list.child(
                div()
                    .id(("row", ix))
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(6.))
                    .h(px(26.))
                    .pad_s(px(8. + row.depth as f32 * 14.))
                    .pad_e(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme.sidebar_accent).text_color(theme.sidebar_accent_foreground))
                    .when(!selected, |d| d.hover(|s| s.bg(theme.sidebar_accent.opacity(0.6))))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if is_dir {
                            if let Some(tree) = this.tree.as_mut() {
                                tree.toggle(&path);
                            }
                            cx.notify();
                        } else {
                            this.open_path(path.clone(), window, cx);
                        }
                    }))
                    .child(Icon::new(icon).size(px(14.)).flex_none().text_color(theme.muted_foreground))
                    .child(div().flex_1().min_w_0().truncate().child(row.entry.name))
                    .children(marker)
                    .context_menu(menu),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(list)
            .child(self.git.clone())
            .into_any_element()
    }

    fn render_outline(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(doc) = self.active_doc().cloned() else {
            return div().id("outline").into_any_element();
        };
        let headings = doc.read(cx).headings(cx);
        let mut list = div()
            .id("outline")
            .flex_1()
            .overflow_y_scroll()
            .px(px(6.))
            .pb(px(12.))
            .text_size(px(13.));
        if headings.is_empty() {
            return list
                .child(
                    div()
                        .px(px(12.))
                        .py(px(6.))
                        .text_color(theme.muted_foreground)
                        .child(t("sidebar.no_headings")),
                )
                .into_any_element();
        }
        let min_level = headings.iter().map(|h| h.1).min().unwrap_or(1);
        for (ix, (leaf, level, text)) in headings.into_iter().enumerate() {
            let doc = doc.clone();
            list = list.child(
                div()
                    .id(("heading", ix))
                    .flex()
                    .items_center()
                    .h(px(26.))
                    .pad_s(px(10. + (level - min_level) as f32 * 14.))
                    .pad_e(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(level == min_level, |d| d.font_weight(FontWeight::MEDIUM))
                    .when(level != min_level, |d| d.text_color(theme.muted_foreground))
                    .hover(|s| s.bg(theme.sidebar_accent.opacity(0.6)).text_color(theme.sidebar_accent_foreground))
                    .on_click(cx.listener(move |_, _, window, cx| {
                        doc.update(cx, |doc, cx| {
                            doc.set_caret(note_core::session::Caret { leaf, offset: 0 }, true, window, cx);
                        });
                        Document::focus(&doc, window, cx);
                    }))
                    .child(div().min_w_0().truncate().child(if text.is_empty() { t("sidebar.empty_heading").to_string() } else { text })),
            );
        }
        list.into_any_element()
    }
}

/// Right-click on tab `ix` of `count`: Chrome's close commands.
fn tab_menu(menu: PopupMenu, this: &WeakEntity<Workspace>, ix: usize, count: usize, active: usize) -> PopupMenu {
    let item = |label: &'static str, which: Option<CloseWhich>, enabled: bool| {
        let this = this.clone();
        PopupMenuItem::new(t(label)).disabled(!enabled).on_click(move |_, window, cx| {
            let _ = this.update(cx, |this, cx| match which {
                Some(which) => this.close_tabs(which, ix, window, cx),
                None => this.close_tab_at(ix, window, cx),
            });
        })
    };
    let beside = this.clone();
    let this = this.clone();
    menu.item(
        // Beside the active tab: not the active tab itself.
        PopupMenuItem::new(t("menu.tab.open_beside")).disabled(ix == active).on_click(move |_, window, cx| {
            let _ = beside.update(cx, |this, cx| this.show_beside(ix, window, cx));
        }),
    )
    .item(
        PopupMenuItem::new(t("menu.tab.move_to_new_window")).disabled(count < 2).on_click(move |_, window, cx| {
            let _ = this.update(cx, |this, cx| this.move_to_new_window(ix, window, cx));
        }),
    )
    .separator()
    .item(item("menu.file.close_tab", None, true))
        .item(item("menu.tab.close_others", Some(CloseWhich::Others), count > 1))
        .item(item("menu.tab.close_right", Some(CloseWhich::Right), ix + 1 < count))
        .item(item("menu.tab.close_left", Some(CloseWhich::Left), ix > 0))
        .separator()
        .item(item("menu.tab.close_all", Some(CloseWhich::All), true))
}

/// The ☰ menu: File, Edit… as submenus, then the app menu's own items
/// (Settings, Quit) at the bottom.
fn app_menu(mut menu: PopupMenu, menus: &[OwnedMenu], window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let Some((app, rest)) = menus.split_first() else { return menu };
    for sub in rest {
        let items = sub.items.clone();
        menu = menu.submenu(sub.name.clone(), window, cx, move |menu, window, cx| {
            menu_items(menu, &items, window, cx)
        });
    }
    menu_items(menu.separator(), &app.items, window, cx)
}

/// A menu bar menu's items, as a popup menu's.
fn menu_items(mut menu: PopupMenu, items: &[OwnedMenuItem], window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    for item in items {
        menu = match item {
            OwnedMenuItem::Separator => menu.separator(),
            OwnedMenuItem::Submenu(sub) => {
                let items = sub.items.clone();
                menu.submenu(sub.name.clone(), window, cx, move |menu, window, cx| {
                    menu_items(menu, &items, window, cx)
                })
            }
            OwnedMenuItem::Action { name, action, checked, disabled, .. } => menu.item(
                PopupMenuItem::new(name.clone())
                    .action(action.boxed_clone())
                    .checked(*checked)
                    .disabled(*disabled),
            ),
            // The system's own menus (Services) exist only on macOS.
            OwnedMenuItem::SystemMenu(_) => menu,
        };
    }
    menu
}

/// The tabs a "close…" command takes, relative to one tab.
/// What an export of `doc` starts from: its text, links and scripts
/// expanded, and the options.
pub(crate) fn export_input(doc: &Document, cx: &App) -> (String, note_export::Options) {
    let title = doc
        .path
        .as_deref()
        .and_then(Path::file_stem)
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| suggested_name(&doc.source(cx)).trim_end_matches(".md").to_string());
    let settings = crate::appearance::AppSettings::get(cx);
    let options = note_export::Options {
        base_dir: doc.path.as_deref().and_then(Path::parent).map(Path::to_path_buf),
        title,
        font_family: settings.font_family.clone(),
        mono_font_family: settings.mono_font_family.clone(),
        slides: settings.slides.clone(),
    };
    let text = note_core::links::expand_wiki_links(&doc.file_text(cx));
    let text = note_core::scripts::expand(&text, settings.superscript, settings.subscript);
    (text, options)
}

/// What View → Open Beside offers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BesideKind {
    Tab,
    Markdown,
    Preview,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CloseWhich {
    Others,
    Right,
    Left,
    All,
}

/// A square icon button for the top bar; `on` marks a mode that is on.
/// A page-menu item that runs `action` and shows its shortcut.
fn menu_action(key: &'static str, action: Box<dyn Action>) -> PopupMenuItem {
    PopupMenuItem::new(t(key)).action(action)
}

/// One of the editor's own actions, by name.
fn editor_action(cx: &App, name: &str) -> Box<dyn Action> {
    cx.build_action(name, None).unwrap_or_else(|_| Box::new(NoAction))
}

fn icon_button(id: &'static str, icon: IconName, on: bool, theme: &gpui_kit::component::Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .cursor_pointer()
        .text_color(if on { theme.foreground } else { theme.muted_foreground })
        .when(on, |d| d.bg(theme.secondary))
        .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(Icon::new(icon).size(px(16.)))
}

/// `path` with the home folder shown as `~`.
fn tilde(path: &Path) -> String {
    match std::env::var_os("HOME").map(PathBuf::from) {
        Some(home) if path.starts_with(&home) => {
            format!("~/{}", path.strip_prefix(&home).unwrap_or(path).display())
        }
        _ => path.display().to_string(),
    }
}

#[derive(Clone, Copy)]
enum ExportFormat {
    Html,
    Docx,
    Pdf,
    Slides,
    /// Through Pandoc: its format name.
    Pandoc(&'static str),
}

impl ExportFormat {
    fn extension(self) -> &'static str {
        match self {
            ExportFormat::Html => "html",
            ExportFormat::Docx => "docx",
            ExportFormat::Pdf | ExportFormat::Slides => "pdf",
            ExportFormat::Pandoc(to) => note_export::pandoc::FORMATS.iter().find(|(f, _)| *f == to).map_or("txt", |(_, ext)| ext),
        }
    }
    fn label(self) -> &'static str {
        match self {
            ExportFormat::Html => "HTML",
            ExportFormat::Docx => "Word",
            ExportFormat::Pdf => "PDF",
            ExportFormat::Slides => t("present.format"),
            ExportFormat::Pandoc("epub") => "EPUB",
            ExportFormat::Pandoc("latex") => "LaTeX",
            ExportFormat::Pandoc("odt") => "OpenDocument",
            ExportFormat::Pandoc(_) => "RTF",
        }
    }
}

/// A file name from the first line of an untitled document.
/// Skips front matter, slide rules and comments (a deck's directives).
fn suggested_name(source: &str) -> String {
    let body = source
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n").map(|(_, body)| body))
        .unwrap_or(source);
    let first = body
        .lines()
        .map(|l| l.trim_start_matches('#').trim())
        .find(|l| !l.is_empty() && !l.chars().all(|c| c == '-') && !(l.starts_with("<!--") && l.ends_with("-->")))
        .unwrap_or(t("document.untitled"));
    let clean: String = first
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(60)
        .collect();
    format!("{}.md", clean.trim())
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_beside(window, cx);
        let bounds = window.bounds();
        self.ui.window = Some(WindowRect {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        });
        if let Some(doc) = self.active_doc() {
            let doc = doc.read(cx);
            window.set_window_title(&doc.title());
            window.set_window_edited(doc.is_dirty());
            window.set_document_path(doc.path.as_deref());
        }

        // The find bar searches whichever tab is active.
        if let (Some(find), Some(doc)) = (self.find.clone(), self.active_doc().cloned()) {
            find.update(cx, |f, cx| f.set_document(&doc, cx));
        }
        // `^x^` / `~x~` turned on or off: read the open documents again.
        let scripts = {
            let s = crate::appearance::AppSettings::get(cx);
            (s.superscript, s.subscript)
        };
        if scripts != self.scripts {
            self.scripts = scripts;
            for doc in self.docs.clone() {
                doc.update(cx, |d, cx| d.reparse(window, cx));
            }
        }
        // The active editor types and fades as the settings and View say.
        if let Some(doc) = self.active_doc().cloned() {
            let settings = crate::appearance::AppSettings::get(cx);
            let typing = markdown_editor::TypingOptions {
                auto_pair: settings.auto_pair,
                smart_punctuation: settings.smart_punctuation,
                quotes: note_core::settings::quote_marks(&settings.quotes, l10n::language()),
                quotes_by_script: settings.quotes == "auto",
                emoji: settings.emoji_shortcodes,
            };
            let focus = self.ui.focus_mode;
            let spell = settings.spell_check;
            let line_numbers = settings.code_line_numbers;
            let completion_open = self.completion.is_some();
            let editor = doc.read(cx).editor.clone();
            editor.update(cx, |e, cx| {
                e.set_typing_options(typing);
                e.set_focus_mode(focus, cx);
                e.set_completion_open(completion_open);
                e.set_code_line_numbers(line_numbers, cx);
                if e.checks_spelling() != spell {
                    let checker: Option<markdown_editor::SpellChecker> =
                        spell.then(|| std::rc::Rc::new(crate::spelling::misspelled) as markdown_editor::SpellChecker);
                    e.set_spell_checker(checker, cx);
                }
            });
        }
        let theme = cx.theme().clone();
        let settings = crate::appearance::AppSettings::get(cx).clone();
        let zen = self.ui.typewriter;
        let title_bar = (!zen).then(|| self.render_title_bar(window, cx));
        let conflict = self.render_conflict(cx);
        let offer = (!zen).then(|| self.render_default_app_offer(cx)).flatten();
        let (sidebar_width, assistant_width) = self.panel_widths(f32::from(window.viewport_size().width), zen);
        let sidebar = (self.ui.sidebar_visible && !zen).then(|| self.render_sidebar(sidebar_width, cx));
        // Zoom scales the document only: the editor area gets its own rem
        // size (see `rem_scope`), the tabs and sidebar keep the window's.
        let doc_rem = window.rem_size() * self.ui.zoom;
        let text_size = rems(settings.font_size / 16.);
        let column = rems(settings.content_width * settings.font_size / 16.);
        // In typewriter mode the first and last lines can reach mid-screen.
        let pad_y: DefiniteLength = if zen {
            (window.viewport_size().height * 0.45).into()
        } else {
            rems(2.).into()
        };
        // One tab's page, or its Markdown in source mode.
        let doc_view = |doc: &Document| -> AnyElement {
            if let Some(view) = &doc.source_view {
                return div()
                    .id(SharedString::from(format!("src-{}", doc.id)))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .justify_center()
                    .py(rems(1.))
                    .child(
                        div().w_full().max_w(column).h_full().px(rems(1.)).child(
                            gpui_kit::component::input::Editor::new(&view.state)
                                .h_full()
                                .bordered(false)
                                .text_size(text_size * 0.9),
                        ),
                    )
                    .into_any_element();
            }
            let mut editor = BlockEditor::new(&doc.editor)
                .image_source(washi_shared::images::resolver(
                    doc.path.as_deref().and_then(Path::parent).map(Path::to_path_buf),
                ))
                .w_full()
                .min_h_full()
                .px(rems(2.))
                .py(pad_y)
                .text_size(text_size);
            if let Some(family) = &settings.font_family {
                editor = editor.font_family(SharedString::from(family.clone()));
            }
            div()
                .id(SharedString::from(format!("doc-{}", doc.id)))
                .flex_1()
                .overflow_y_scroll()
                .track_scroll(&doc.scroll)
                .child(
                    // The editor applies its own styles inside; the column
                    // width lives on a wrapper so the column can be centered.
                    div()
                        .w_full()
                        .flex()
                        .justify_center()
                        .min_h_full()
                        // Each paragraph lines up by its own direction, not the window's.
                        .text_left()
                        .child(div().w_full().max_w(column).min_h_full().child(editor)),
                )
                .into_any_element()
        };
        let editor = self.active_doc().map(|doc| crate::rem_scope::rem_scope(doc_rem, doc_view(doc.read(cx))).into_any_element());
        // A split shows something beside the active tab (not while typing
        // in typewriter mode).
        let editor = match editor {
            Some(editor) if self.beside.is_some() && !zen => {
                let mirror = (column, text_size * 0.9);
                Some(self.render_split(editor, &doc_view, doc_rem, mirror, cx))
            }
            editor => editor,
        };
        let mut status = match self.active_doc().map(|d| d.read(cx).is_dirty()) {
            Some(true) => t("status.edited").to_string(),
            _ => t("status.clean").to_string(),
        };
        if self.active_doc().is_some_and(|d| d.read(cx).is_source_mode()) {
            status.push_str("  ·  ");
            status.push_str(t("status.source"));
        }
        if !self.status.is_empty() {
            status.push_str("  ·  ");
            status.push_str(&self.status);
        }
        if let Some(url) = &self.hovered_link {
            status = tf("status.link", &[("url", url)]);
        }
        let zoom_label = ((self.ui.zoom - 1.).abs() > 0.001).then(|| format!("{:.0}%", self.ui.zoom * 100.));
        let sync_label = self.git.read(cx).status_label(cx).map(|(text, error)| {
            div()
                .id("git-status")
                .flex_none()
                .flex()
                .row_dir()
                .items_center()
                .gap(px(4.))
                .px(px(6.))
                .rounded(px(4.))
                .cursor_pointer()
                .when(error, |d| d.text_color(theme.danger))
                .hover(|s| s.bg(theme.secondary).text_color(theme.foreground))
                .tooltip(tip(t("git.sync_now"), None))
                .on_click(cx.listener(|this, _, _, cx| this.git.update(cx, |git, cx| git.status_clicked(cx))))
                .child(Icon::new(IconName::RefreshCw).size(px(11.)))
                .child(text)
        });
        self.refresh_stats(cx);
        let stats = self.stats_label(cx);
        let status_bar = (!zen).then(|| {
            div()
                .flex()
                .row_dir()
                .flex_none()
                .items_center()
                .gap(px(12.))
                .h(px(26.))
                .px(px(14.))
                .text_size(px(11.5))
                .text_color(theme.muted_foreground)
                .child(div().flex_1().min_w_0().truncate().child(status))
                .children(stats.map(|s| div().min_w_0().truncate().child(s)))
                .children(sync_label)
                .children(zoom_label.map(|z| {
                    div()
                        .id("zoom-reset")
                        .flex_none()
                        .px(px(6.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.secondary).text_color(theme.foreground))
                        .tooltip(tip(t("menu.view.actual_size"), Some(Box::new(ZoomReset))))
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(ZoomReset), cx))
                        .child(z)
                }))
        });
        let sidebar_shown = sidebar.is_some();
        let assistant_shown = self.ui.assistant_visible && !zen;
        let assistant = assistant_shown.then(|| {
            div()
                .relative()
                .flex_none()
                .w(px(assistant_width))
                .h_full()
                .child(self.assistant.clone())
                .child(self.resize_handle(Panel::Assistant, cx).start_0())
        });
        // The document sits on the window's frame (the sidebar's color) as
        // a sheet with a rounded corner.
        let sheet = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(theme.background)
            .when(!zen, |d| d.border_t_1().border_color(theme.border))
            .when(sidebar_shown, |d| d.border_s1().rounded_ts(px(10.)))
            .when(assistant_shown, |d| d.border_e1().rounded_te(px(10.)))
            // Files dropped on the page: pictures shown, others linked,
            // notes and folders opened.
            .id("sheet")
            .drag_over::<ExternalPaths>({
                let tint = theme.drop_target;
                move |style, _, _, _| style.bg(tint)
            })
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                cx.stop_propagation();
                this.drop_paths(paths.paths().to_vec(), true, window, cx);
            }))
            .children(offer)
            .children(conflict)
            .children(self.find.clone())
            .children(editor)
            .children(status_bar)
            // The panel for the link / picture / HTML at the caret, over the
            // text, under the caret.
            .children(self.active_doc().and_then(|doc| doc.read(cx).inspector.clone()).and_then(|inspector| {
                let at = inspector.read(cx).anchor(cx)?;
                Some(deferred(anchored().position(at).snap_to_window_with_margin(px(8.)).child(inspector)).with_priority(1))
            }));

        let quick_open = self.quick_open.clone().map(|q| {
            let x = ((window.viewport_size().width - px(580.)) / 2.).max(px(8.));
            deferred(anchored().position(point(x, px(64.))).snap_to_window_with_margin(px(8.)).child(q)).with_priority(2)
        });
        let sync_setup = self.sync_setup.clone().map(|card| {
            let x = ((window.viewport_size().width - px(520.)) / 2.).max(px(8.));
            deferred(anchored().position(point(x, px(64.))).snap_to_window_with_margin(px(8.)).child(card)).with_priority(2)
        });
        let completion = self.completion.as_ref().and_then(|completion| {
            let doc = self.active_doc()?;
            let caret = doc.read(cx).editor.read(cx).caret_bounds()?;
            let this = cx.entity().downgrade();
            let list = completion.render(
                move |ix, window, cx| {
                    let _ = this.update(cx, |this, cx| this.accept_completion(ix, window, cx));
                },
                cx,
            );
            Some(deferred(anchored().position(point(caret.left(), caret.bottom() + px(4.))).snap_to_window_with_margin(px(8.)).child(list)).with_priority(1))
        });
        let page_menu = self.page_menu.as_ref().map(|page| {
            deferred(anchored().position(page.at).snap_to_window_with_margin(px(8.)).child(page.menu.clone())).with_priority(2)
        });
        let code_lang = self.render_code_language(window, cx);
        let root = self.register_format_actions(div(), cx);
        root
            .key_context("Workspace")
            .children(code_lang)
            .children(quick_open)
            .children(sync_setup)
            .children(completion)
            .children(page_menu)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                // Enter, Tab and arrows come as editor actions
                // (`CompletionKey`); Esc has no binding there.
                let _ = window;
                if this.completion.is_some() && event.keystroke.key == "escape" {
                    this.completion = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.drop_paths(paths.paths().to_vec(), false, window, cx);
            }))
            .on_action(cx.listener(Self::on_print))
            .on_action(cx.listener(Self::on_open_beside_tab))
            .on_action(cx.listener(Self::on_open_beside_markdown))
            .on_action(cx.listener(Self::on_open_beside_preview))
            .on_action(cx.listener(Self::on_close_split))
            .on_action(cx.listener(Self::on_export_epub))
            .on_action(cx.listener(Self::on_export_latex))
            .on_action(cx.listener(Self::on_export_odt))
            .on_action(cx.listener(Self::on_export_rtf))
            .on_action(cx.listener(Self::on_toggle_focus_mode))
            .on_action(cx.listener(Self::on_find))
            .on_action(cx.listener(Self::on_find_replace))
            .on_action(cx.listener(Self::on_find_next))
            .on_action(cx.listener(Self::on_find_previous))
            .on_action(cx.listener(Self::on_search_folder))
            .on_action(cx.listener(Self::on_quick_open))
            .on_action(cx.listener(Self::on_open_recent))
            .on_action(cx.listener(Self::on_clear_recent))
            // ⌘F and ⇧⌘F in a text field (the chat, say) reach us as the
            // field's own search actions.
            .on_action(cx.listener(|this, _: &gpui_kit::component::input::Search, window, cx| this.open_find(false, window, cx)))
            .on_action(cx.listener(|this, _: &gpui_kit::component::input::Replace, window, cx| this.on_search_folder(&SearchFolder, window, cx)))
            .on_action(cx.listener(Self::on_new))
            .on_action(cx.listener(Self::on_open))
            .on_action(cx.listener(Self::on_open_folder))
            .on_action(cx.listener(Self::on_close_folder))
            .on_action(cx.listener(Self::on_clone_repository))
            .on_action(cx.listener(Self::on_save))
            .on_action(cx.listener(Self::on_save_as))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_next_tab))
            .on_action(cx.listener(Self::on_prev_tab))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_show_files))
            .on_action(cx.listener(Self::on_show_outline))
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::on_close_window))
            .on_action(cx.listener(|this, _: &MoveTabToNewWindow, window, cx| this.move_to_new_window(this.active, window, cx)))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_toggle_source))
            .on_action(cx.listener(Self::on_toggle_typewriter))
            .on_action(cx.listener(Self::on_exit_typewriter))
            .on_action(cx.listener(Self::on_insert_picture))
            .on_action(cx.listener(Self::on_toggle_assistant))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let Some(panel) = this.resizing else { return };
                if event.pressed_button == Some(MouseButton::Left) {
                    this.resize_panel(panel, event.position.x, window, cx);
                } else {
                    this.end_resize(cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.end_resize(cx)))
            .when(self.resizing.is_some(), |d| d.cursor_col_resize())
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.sidebar)
            .text_color(theme.foreground)
            // Labels line up on the reading side.
            .align_start()
            .children(title_bar)
            // Typewriter mode hides the chrome; a strip stays to drag by.
            .when(zen, |d| d.child(self.render_zen_strip(window, cx)))
            .child(
                div()
                    .flex()
                    .row_dir()
                    .flex_1()
                    .min_h_0()
                    .children(sidebar)
                    .child(sheet)
                    .children(assistant),
            )
            .relative()
            .children(crate::decorations::resize_edges(window))
    }
}
