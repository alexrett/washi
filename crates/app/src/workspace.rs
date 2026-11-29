//! The window: tabs of documents, a sidebar (folder tree, outline) and hot
//! exit. Nothing is ever lost on quit or crash: unsaved text is written to
//! the session store at most ~300 ms after it was typed.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::StreamExt as _;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use markdown_editor::BlockEditor;
use note_core::session::{Loaded, Session, SessionStore, UiState, WindowRect};

use crate::actions::*;
use crate::document::{Conflict, Document, DocumentEvent};
use crate::filetree::FileTree;
use crate::watch::Watcher;

const BASE_REM: f32 = 16.;
const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 3.0;
const FLUSH_DELAY: Duration = Duration::from_millis(300);

/// The session store shared with background writes. `last` is the number
/// of the newest job written, so an older job that runs late is skipped.
struct Persist {
    store: SessionStore,
    last: Mutex<u64>,
}

/// One batch of session writes, built on the main thread.
struct FlushJob {
    seq: u64,
    buffers: Vec<(String, String)>,
    bases: Vec<(String, String)>,
    session: Session,
    remove: Vec<String>,
}

impl FlushJob {
    fn run(self, persist: &Persist) -> Result<(), String> {
        let mut last = persist.last.lock().unwrap_or_else(|e| e.into_inner());
        if self.seq < *last {
            return Ok(());
        }
        *last = self.seq;
        let store = &persist.store;
        let err = |e: std::io::Error| e.to_string();
        // Buffers first: a buffer on disk makes its tab unsaved on restore
        // even if the crash comes before session.json is written.
        for (id, text) in &self.bases {
            store.write_base(id, text).map_err(err)?;
        }
        for (id, text) in &self.buffers {
            store.write_buffer(id, text).map_err(err)?;
        }
        store.save(&self.session).map_err(err)?;
        // Only now that session.json no longer needs them.
        for id in &self.remove {
            store.remove_buffer(id).map_err(err)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SidebarTab {
    Files,
    Outline,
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
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn restore(
        store: SessionStore,
        loaded: Loaded,
        open_paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (watcher, mut changes) = Watcher::new();
        let mut subscriptions = Vec::new();
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                // Pick up keymap.json edited in another app.
                crate::keys::Keymap::reload_if_changed(cx);
            } else {
                this.flush(cx);
            }
        }));
        subscriptions.push(cx.observe_window_appearance(window, |_, window, cx| {
            let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
            crate::appearance::apply(Some(dark), cx);
        }));

        // Closing the window is quitting: hot exit, no questions.
        let handle = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            if let Some(this) = handle.upgrade() {
                this.update(cx, |this, cx| this.flush_blocking(cx));
            }
            cx.defer(|cx| cx.quit());
            true
        });

        let Loaded { session, recovered } = loaded;
        let mut this = Self {
            persist: Arc::new(Persist {
                store,
                last: Mutex::new(0),
            }),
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
        // Nothing to lose any more: tabs that came back own their buffers.
        let kept = this.session(cx);
        this.persist.store.collect_garbage(&kept);

        this.open_paths(open_paths, window, cx);
        if this.docs.is_empty() {
            this.new_tab(window, cx);
        }
        if !recovered.is_empty() {
            this.status = format!("Восстановлено несохранённых текстов: {}", recovered.len()).into();
        } else if !missing.is_empty() {
            this.status = format!("Не найдены: {}", missing.join(", ")).into();
        }

        let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
        crate::appearance::apply(Some(dark), cx);
        window.set_rem_size(px(BASE_REM * this.ui.zoom));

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
                DocumentEvent::Edited => this.schedule_flush(cx),
                DocumentEvent::StateChanged => {
                    this.update_watches(cx);
                    this.schedule_flush(cx);
                }
                DocumentEvent::CaretMoved => {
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

    fn active_doc(&self) -> Option<&Entity<Document>> {
        self.docs.get(self.active)
    }

    fn focus_active(&self, window: &mut Window, cx: &mut App) {
        if let Some(doc) = self.active_doc() {
            Document::focus(doc, window, cx);
        }
    }

    // ---- hot exit ---------------------------------------------------------

    fn session(&self, cx: &App) -> Session {
        Session {
            tabs: self.docs.iter().map(|d| d.read(cx).record(cx)).collect(),
            active: self.active,
            ui: self.ui.clone(),
            ..Default::default()
        }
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

    fn build_job(&mut self, cx: &mut Context<Self>) -> FlushJob {
        self.flush_seq += 1;
        let mut job = FlushJob {
            seq: self.flush_seq,
            buffers: Vec::new(),
            bases: Vec::new(),
            session: self.session(cx),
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
                    this.status = format!("Не удалось сохранить сессию: {e}").into();
                    cx.notify();
                });
            }
        }));
    }

    /// Write the session now, on this thread (quit, window close).
    fn flush_blocking(&mut self, cx: &mut Context<Self>) {
        self.flush_timer = None;
        let job = self.build_job(cx);
        if let Err(e) = job.run(&self.persist) {
            eprintln!("note-writer: session flush failed: {e}");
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
        if let Some(ix) = self
            .docs
            .iter()
            .position(|d| d.read(cx).path.as_deref() == Some(path.as_path()))
        {
            self.activate(ix, window, cx);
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
                self.status = SharedString::default();
            }
            Err(e) => self.status = format!("Не открыть {e}").into(),
        }
        self.update_watches(cx);
        self.focus_active(window, cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    fn new_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = SessionStore::new_id();
        if let Ok(doc) = self.new_document(window, cx, move |window, cx| Ok(Document::untitled(id, window, cx))) {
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
            self.active = ix;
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
            &format!("Сохранить изменения в «{title}»?"),
            Some("Если не сохранить, изменения пропадут."),
            &["Сохранить", "Не сохранять", "Отмена"],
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
            let Ok(Ok(Some(path))) = target.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(doc) = doc.upgrade() {
                    this.finish_save(&doc, path, close, window, cx);
                }
            });
        })
        .detach();
    }

    fn finish_save(&mut self, doc: &Entity<Document>, path: PathBuf, close: bool, window: &mut Window, cx: &mut Context<Self>) {
        match doc.update(cx, |doc, cx| doc.save_to(path, cx)) {
            Ok(()) => {
                self.status = "Сохранено".into();
                if close && let Some(ix) = self.docs.iter().position(|d| d == doc) {
                    self.remove_tab(ix, window, cx);
                }
            }
            Err(e) => self.status = format!("Не сохранить {e}").into(),
        }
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
        self.ui.sidebar_root = Some(root);
        self.ui.sidebar_visible = true;
        self.ui.sidebar_tab = "files".into();
        self.update_watches(cx);
        self.schedule_flush(cx);
        cx.notify();
    }

    fn update_watches(&mut self, cx: &App) {
        let mut wanted: HashSet<(PathBuf, bool)> = HashSet::new();
        for doc in &self.docs {
            if let Some(dir) = doc.read(cx).path.as_deref().and_then(Path::parent) {
                wanted.insert((dir.to_path_buf(), false));
            }
        }
        if let Some(tree) = &self.tree {
            wanted.insert((tree.root.clone(), true));
        }
        self.watcher.set(wanted);
    }

    fn on_fs_changes(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let paths: HashSet<PathBuf> = paths.into_iter().collect();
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
            prompt: Some("Открыть".into()),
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
            prompt: Some("Открыть папку".into()),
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
        self.flush_blocking(cx);
        cx.quit();
    }

    fn set_zoom(&mut self, zoom: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        window.set_rem_size(px(BASE_REM * self.ui.zoom));
        window.refresh();
        self.schedule_flush(cx);
        cx.notify();
    }

    fn on_zoom_in(&mut self, _: &ZoomIn, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.ui.zoom * ZOOM_STEP, window, cx);
    }

    fn on_zoom_out(&mut self, _: &ZoomOut, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.ui.zoom / ZOOM_STEP, window, cx);
    }

    fn on_zoom_reset(&mut self, _: &ZoomReset, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(1.0, window, cx);
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        let dark = !cx.theme().mode.is_dark();
        crate::appearance::AppSettings::update(cx, |s| {
            s.theme = if dark { note_core::settings::THEME_DARK } else { note_core::settings::THEME_LIGHT }.into()
        });
    }

    fn on_toggle_source(&mut self, _: &ToggleSource, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(doc) = self.active_doc().cloned() {
            doc.update(cx, |doc, cx| doc.toggle_source(window, cx));
            Document::focus(&doc, window, cx);
        }
    }

    // ---- export -------------------------------------------------------------

    fn export(&mut self, format: ExportFormat, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.active_doc().cloned() else { return };
        let (markdown, path, title) = {
            let doc = doc.read(cx);
            let title = doc
                .path
                .as_deref()
                .and_then(Path::file_stem)
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| suggested_name(&doc.source(cx)).trim_end_matches(".md").to_string());
            (doc.file_text(cx), doc.path.clone(), title)
        };
        let settings = crate::appearance::AppSettings::get(cx).clone();
        let options = note_export::Options {
            base_dir: path.as_deref().and_then(Path::parent).map(Path::to_path_buf),
            title: title.clone(),
            font_family: settings.font_family.clone(),
            mono_font_family: settings.mono_font_family.clone(),
        };
        let dir = options
            .base_dir
            .clone()
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_default();
        let target = cx.prompt_for_new_path(&dir, Some(&format!("{title}.{}", format.extension())));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(target))) = target.await else { return };
            let _ = this.update(cx, |this, cx| {
                this.status = format!("Экспорт в {}…", format.label()).into();
                cx.notify();
            });
            let result = cx
                .background_spawn(async move {
                    let bytes = match format {
                        ExportFormat::Html => Ok(note_export::to_html(&markdown, &options).into_bytes()),
                        ExportFormat::Docx => note_export::to_docx(&markdown, &options),
                        ExportFormat::Pdf => note_export::to_pdf(&markdown, &options),
                    }?;
                    note_core::fsio::write_atomic(&target, &bytes).map_err(|e| e.to_string())?;
                    Ok::<PathBuf, String>(target)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(target) => {
                        let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        format!("Экспортировано: {name}").into()
                    }
                    Err(e) => format!("Экспорт не удался: {e}").into(),
                };
                cx.notify();
            });
        })
        .detach();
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

    // ---- edit and format -----------------------------------------------------

    /// Send an edit command to whichever editor the active tab shows.
    fn forward(&mut self, wysiwyg: &str, source: Box<dyn Action>, window: &mut Window, cx: &mut Context<Self>) {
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
        let Some(doc) = self.active_doc().cloned() else { return };
        if doc.read(cx).is_source_mode() {
            self.status = "Форматирование работает в WYSIWYG (⌘/ — выйти из исходника)".into();
            cx.notify();
            return;
        }
        let editor = doc.read(cx).editor.clone();
        let result = editor.update(cx, |state, cx| state.run(command, cx));
        if let Err(e) = result {
            self.status = format!("Не получилось: {e:?}").into();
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

    // ---- rendering --------------------------------------------------------

    fn render_tabs(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let mut bar = div()
            .id("tabs")
            .flex()
            .flex_row()
            .flex_none()
            .overflow_x_scroll()
            .bg(theme.tab_bar)
            .border_b_1()
            .border_color(theme.border);
        for (ix, doc) in self.docs.iter().enumerate() {
            let doc = doc.read(cx);
            let active = ix == self.active;
            let dirty = doc.is_dirty();
            let close = div()
                .id(("close", ix))
                .size(rems(1.1))
                .flex()
                .items_center()
                .justify_center()
                .rounded_sm()
                .text_color(theme.muted_foreground)
                .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close_tab_at(ix, window, cx);
                }))
                .child(if dirty {
                    div().size(rems(0.45)).rounded_full().bg(theme.muted_foreground).into_any_element()
                } else {
                    div().text_xs().child(IconName::X).into_any_element()
                });
            bar = bar.child(
                div()
                    .id(("tab", ix))
                    .group("tab")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rems(0.4))
                    .pl(rems(0.75))
                    .pr(rems(0.4))
                    .py(rems(0.35))
                    .max_w(rems(14.))
                    .border_r_1()
                    .border_color(theme.border)
                    .text_sm()
                    .cursor_pointer()
                    .when(active, |d| d.bg(theme.tab_active).text_color(theme.tab_active_foreground))
                    .when(!active, |d| d.text_color(theme.tab_foreground).hover(|s| s.bg(theme.secondary)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| this.activate(ix, window, cx)),
                    )
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(move |this, _, window, cx| this.close_tab_at(ix, window, cx)),
                    )
                    .child(div().truncate().child(doc.title()))
                    .child(close),
            );
        }
        bar.child(
            div()
                .id("new-tab")
                .px(rems(0.6))
                .flex()
                .items_center()
                .text_color(theme.muted_foreground)
                .cursor_pointer()
                .hover(|s| s.text_color(theme.foreground))
                .on_click(cx.listener(|this, _, window, cx| this.new_tab(window, cx)))
                .child(IconName::Plus),
        )
        .into_any_element()
    }

    fn render_conflict(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let doc = self.active_doc()?.clone();
        let conflict = doc.read(cx).conflict.clone()?;
        let theme = cx.theme().clone();
        let message = match conflict {
            Conflict::Changed(_) => "Файл изменился на диске, а здесь есть несохранённые правки.",
            Conflict::Deleted => "Файл удалён или перемещён на диске. Текст сохранён здесь.",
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
            .flex_row()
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
            row = row.child(button("take-disk", "Загрузить с диска").on_click(cx.listener(
                move |_, _, window, cx| d1.update(cx, |d, cx| d.take_disk_version(window, cx)),
            )));
        }
        Some(
            row.child(
                button("keep-mine", "Оставить мою версию")
                    .on_click(cx.listener(move |_, _, _, cx| d2.update(cx, |d, cx| d.keep_mine(cx)))),
            )
            .into_any_element(),
        )
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let tab = if self.ui.sidebar_tab == "outline" {
            SidebarTab::Outline
        } else {
            SidebarTab::Files
        };
        let switch = |id: &'static str, label: &'static str, on: bool| {
            div()
                .id(id)
                .flex_1()
                .text_center()
                .py(rems(0.2))
                .rounded_md()
                .cursor_pointer()
                .when(on, |d| d.bg(theme.background).text_color(theme.foreground).shadow_xs())
                .when(!on, |d| d.text_color(theme.muted_foreground))
                .child(label)
        };
        let header = div()
            .flex()
            .flex_row()
            .gap(rems(0.25))
            .m(rems(0.5))
            .p(rems(0.2))
            .rounded_lg()
            .bg(theme.secondary)
            .text_xs()
            .child(switch("sb-files", "Файлы", tab == SidebarTab::Files).on_click(cx.listener(
                |this, _, window, cx| this.on_show_files(&ShowFiles, window, cx),
            )))
            .child(switch("sb-outline", "Оглавление", tab == SidebarTab::Outline).on_click(
                cx.listener(|this, _, window, cx| this.on_show_outline(&ShowOutline, window, cx)),
            ));
        let body = match tab {
            SidebarTab::Files => self.render_files(cx),
            SidebarTab::Outline => self.render_outline(cx),
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.ui.sidebar_width))
            .h_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .border_r_1()
            .border_color(theme.sidebar_border)
            .child(header)
            .child(body)
            .into_any_element()
    }

    fn render_files(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let active_path = self.active_doc().and_then(|d| d.read(cx).path.clone());
        let Some(tree) = self.tree.as_mut() else {
            return div()
                .id("files")
                .flex_1()
                .p(rems(1.))
                .text_sm()
                .text_color(theme.muted_foreground)
                .child("Папка не открыта.")
                .child(
                    div()
                        .id("open-folder")
                        .mt(rems(0.5))
                        .text_color(theme.link)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| this.on_open_folder(&OpenFolder, window, cx)))
                        .child("Открыть папку… (⌘⇧O)"),
                )
                .into_any_element();
        };
        let root_name = tree.root_name();
        let rows = tree.rows();
        let mut list = div()
            .id("files")
            .flex_1()
            .overflow_y_scroll()
            .pb(rems(1.))
            .text_sm()
            .child(
                div()
                    .px(rems(0.75))
                    .py(rems(0.25))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.muted_foreground)
                    .truncate()
                    .child(root_name.to_uppercase()),
            );
        for (ix, row) in rows.into_iter().enumerate() {
            let selected = active_path.as_deref() == Some(row.entry.path.as_path());
            let path = row.entry.path.clone();
            let is_dir = row.entry.is_dir;
            let icon = match (is_dir, row.expanded) {
                (true, true) => IconName::ChevronDown,
                (true, false) => IconName::ChevronRight,
                (false, _) => IconName::FileText,
            };
            list = list.child(
                div()
                    .id(("row", ix))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(rems(0.35))
                    .pl(rems(0.6 + row.depth as f32 * 0.9))
                    .pr(rems(0.5))
                    .py(rems(0.15))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(theme.sidebar_accent).text_color(theme.sidebar_accent_foreground))
                    .when(!selected, |d| d.hover(|s| s.bg(theme.sidebar_accent.opacity(0.5))))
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
                    .child(div().flex_none().text_color(theme.muted_foreground).child(icon))
                    .child(div().truncate().child(row.entry.name)),
            );
        }
        list.into_any_element()
    }

    fn render_outline(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(doc) = self.active_doc().cloned() else {
            return div().id("outline").into_any_element();
        };
        let headings = doc.read(cx).headings(cx);
        let mut list = div().id("outline").flex_1().overflow_y_scroll().pb(rems(1.)).text_sm();
        if headings.is_empty() {
            return list
                .child(
                    div()
                        .p(rems(1.))
                        .text_color(theme.muted_foreground)
                        .child("В документе нет заголовков."),
                )
                .into_any_element();
        }
        let min_level = headings.iter().map(|h| h.1).min().unwrap_or(1);
        for (ix, (leaf, level, text)) in headings.into_iter().enumerate() {
            let doc = doc.clone();
            list = list.child(
                div()
                    .id(("heading", ix))
                    .pl(rems(0.75 + (level - min_level) as f32 * 0.9))
                    .pr(rems(0.5))
                    .py(rems(0.15))
                    .truncate()
                    .cursor_pointer()
                    .when(level == min_level, |d| d.font_weight(FontWeight::MEDIUM))
                    .hover(|s| s.bg(theme.sidebar_accent.opacity(0.5)))
                    .on_click(cx.listener(move |_, _, window, cx| {
                        doc.update(cx, |doc, cx| {
                            doc.set_caret(note_core::session::Caret { leaf, offset: 0 }, true, window, cx);
                        });
                        Document::focus(&doc, window, cx);
                    }))
                    .child(if text.is_empty() { "(пусто)".to_string() } else { text }),
            );
        }
        list.into_any_element()
    }
}

#[derive(Clone, Copy)]
enum ExportFormat {
    Html,
    Docx,
    Pdf,
}

impl ExportFormat {
    fn extension(self) -> &'static str {
        match self {
            ExportFormat::Html => "html",
            ExportFormat::Docx => "docx",
            ExportFormat::Pdf => "pdf",
        }
    }
    fn label(self) -> &'static str {
        match self {
            ExportFormat::Html => "HTML",
            ExportFormat::Docx => "Word",
            ExportFormat::Pdf => "PDF",
        }
    }
}

/// A file name from the first line of an untitled document.
fn suggested_name(source: &str) -> String {
    let first = source
        .lines()
        .map(|l| l.trim_start_matches('#').trim())
        .find(|l| !l.is_empty())
        .unwrap_or("Без имени");
    let clean: String = first
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(60)
        .collect();
    format!("{}.md", clean.trim())
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

        let theme = cx.theme().clone();
        let settings = crate::appearance::AppSettings::get(cx).clone();
        let zen = self.ui.typewriter;
        let tabs = (!zen).then(|| self.render_tabs(cx));
        let conflict = self.render_conflict(cx);
        let sidebar = (self.ui.sidebar_visible && !zen).then(|| self.render_sidebar(cx));
        let text_size = rems(settings.font_size / 16.);
        let column = rems(settings.content_width * settings.font_size / 16.);
        // In typewriter mode the first and last lines can reach mid-screen.
        let pad_y = if zen {
            window.viewport_size().height * 0.45
        } else {
            px(32.) * self.ui.zoom
        };
        let editor = self.active_doc().map(|doc| {
            let doc = doc.read(cx);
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
                .image_source(crate::images::resolver(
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
                        .child(div().w_full().max_w(column).min_h_full().child(editor)),
                )
                .into_any_element()
        });
        let mut status = match self.active_doc().map(|d| d.read(cx).is_dirty()) {
            Some(true) => "изменён (сохранён в сессии)".to_string(),
            _ => "сохранён".to_string(),
        };
        if self.active_doc().is_some_and(|d| d.read(cx).is_source_mode()) {
            status.push_str("  ·  исходник (⌘/)");
        }
        status.push_str(&format!("  ·  масштаб {:.0}%", self.ui.zoom * 100.));
        if !self.status.is_empty() {
            status.push_str("  ·  ");
            status.push_str(&self.status);
        }

        let root = self.register_format_actions(div(), cx);
        root
            .key_context("Workspace")
            .on_action(cx.listener(Self::on_new))
            .on_action(cx.listener(Self::on_open))
            .on_action(cx.listener(Self::on_open_folder))
            .on_action(cx.listener(Self::on_save))
            .on_action(cx.listener(Self::on_save_as))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_next_tab))
            .on_action(cx.listener(Self::on_prev_tab))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_show_files))
            .on_action(cx.listener(Self::on_show_outline))
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::on_zoom_in))
            .on_action(cx.listener(Self::on_zoom_out))
            .on_action(cx.listener(Self::on_zoom_reset))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_toggle_source))
            .on_action(cx.listener(Self::on_toggle_typewriter))
            .size_full()
            .flex()
            .flex_row()
            .bg(theme.background)
            .text_color(theme.foreground)
            .children(sidebar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .children(tabs)
                    .children(conflict)
                    .children(editor)
                    .when(!zen, |d| d.child(
                        div()
                            .flex_none()
                            .px(rems(0.75))
                            .py(rems(0.25))
                            .border_t_1()
                            .border_color(theme.border)
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .truncate()
                            .child(status),
                    )),
            )
    }
}
