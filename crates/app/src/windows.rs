//! The app's windows. Each has its own tabs and folder; they share one
//! session file, the recent lists and the settings. Files from Finder or a
//! later launch go to the window that was last in front.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use gpui_kit::*;
use note_core::session::{AppSession, RECENT_FILES, RECENT_FOLDERS, Session, SessionStore, TabRecord, UiState};

use crate::workspace::Workspace;

/// How far a new window sits from the one it was opened from.
const CASCADE: f32 = 24.;

/// What was last written: the newest session, and per window its newest
/// batch of buffers.
#[derive(Default)]
pub struct Written {
    session: u64,
    windows: HashMap<u64, u64>,
}

/// The session store shared with background writes.
pub struct Persist {
    pub store: SessionStore,
    pub last: Mutex<Written>,
}

/// One batch of session writes, built on the main thread.
pub struct FlushJob {
    /// Numbers the sessions of all windows.
    pub seq: u64,
    /// The window it comes from, and its own count: a window's older batch
    /// that runs late (after a blocking flush) would put back older text.
    pub window: u64,
    pub window_seq: u64,
    pub buffers: Vec<(String, String)>,
    pub bases: Vec<(String, String)>,
    pub session: AppSession,
    pub remove: Vec<String>,
}

impl FlushJob {
    pub fn run(self, persist: &Persist) -> Result<(), String> {
        let mut last = persist.last.lock().unwrap_or_else(|e| e.into_inner());
        let store = &persist.store;
        let err = |e: std::io::Error| e.to_string();
        let written = last.windows.entry(self.window).or_default();
        if self.window_seq >= *written {
            *written = self.window_seq;
            // Buffers first: a buffer on disk makes its tab unsaved on
            // restore even if the crash comes before session.json is written.
            for (id, text) in &self.bases {
                store.write_base(id, text).map_err(err)?;
            }
            for (id, text) in &self.buffers {
                store.write_buffer(id, text).map_err(err)?;
            }
        }
        // A newer session from another window already has this one's tabs
        // as they are now.
        if self.seq > last.session {
            last.session = self.seq;
            store.save(&self.session).map_err(err)?;
        }
        // Only now that session.json no longer needs them.
        for id in &self.remove {
            store.remove_buffer(id).map_err(err)?;
        }
        Ok(())
    }
}

struct Slot {
    workspace: WeakEntity<Workspace>,
    handle: AnyWindowHandle,
    /// The window's tabs and looks as of its last flush.
    record: Session,
}

pub struct Windows {
    persist: Arc<Persist>,
    seq: u64,
    slots: Vec<Slot>,
    /// The window last in front.
    front: Option<EntityId>,
    recent_files: Vec<PathBuf>,
    recent_folders: Vec<PathBuf>,
}

impl Global for Windows {}

impl Windows {
    pub fn init(store: SessionStore, session: &AppSession, cx: &mut App) {
        cx.set_global(Windows {
            persist: Arc::new(Persist { store, last: Mutex::new(Written::default()) }),
            seq: 0,
            slots: Vec::new(),
            front: None,
            recent_files: session.recent_files.clone(),
            recent_folders: session.recent_folders.clone(),
        });
        Self::sync_recent(cx);
    }

    pub fn persist(cx: &App) -> Arc<Persist> {
        cx.global::<Windows>().persist.clone()
    }

    pub fn register(workspace: WeakEntity<Workspace>, handle: AnyWindowHandle, record: Session, cx: &mut App) {
        let this = cx.global_mut::<Windows>();
        this.front = Some(workspace.entity_id());
        this.slots.push(Slot { workspace, handle, record });
    }

    /// A window closed for good (not the last, which quits): the session
    /// forgets it.
    pub fn unregister(id: EntityId, cx: &mut App) {
        let this = cx.global_mut::<Windows>();
        this.slots.retain(|s| s.workspace.entity_id() != id);
        if this.front == Some(id) {
            this.front = this.slots.last().map(|s| s.workspace.entity_id());
        }
    }

    pub fn set_front(id: EntityId, cx: &mut App) {
        cx.global_mut::<Windows>().front = Some(id);
    }

    pub fn count(cx: &App) -> usize {
        cx.global::<Windows>().slots.len()
    }

    /// Keep window `id`'s record; the number and contents of the session to
    /// write with it.
    pub fn session(id: EntityId, record: Session, cx: &mut App) -> (u64, AppSession) {
        let this = cx.global_mut::<Windows>();
        if let Some(slot) = this.slots.iter_mut().find(|s| s.workspace.entity_id() == id) {
            slot.record = record;
        }
        this.seq += 1;
        (this.seq, this.app_session())
    }

    fn app_session(&self) -> AppSession {
        AppSession {
            windows: self.slots.iter().map(|s| s.record.clone()).collect(),
            front: self
                .front
                .and_then(|id| self.slots.iter().position(|s| s.workspace.entity_id() == id))
                .unwrap_or(0),
            recent_files: self.recent_files.clone(),
            recent_folders: self.recent_folders.clone(),
            ..Default::default()
        }
    }

    /// Delete the buffers of tabs no window has (after all came back).
    pub fn collect_garbage(cx: &App) {
        let this = cx.global::<Windows>();
        this.persist.store.collect_garbage(&this.app_session());
    }

    /// The window last in front.
    pub fn front(cx: &App) -> Option<(AnyWindowHandle, WeakEntity<Workspace>)> {
        let this = cx.global::<Windows>();
        let slot = this
            .front
            .and_then(|id| this.slots.iter().find(|s| s.workspace.entity_id() == id))
            .or(this.slots.last())?;
        Some((slot.handle, slot.workspace.clone()))
    }

    /// Every window but `id`.
    pub fn others(id: EntityId, cx: &App) -> Vec<(AnyWindowHandle, WeakEntity<Workspace>)> {
        cx.global::<Windows>()
            .slots
            .iter()
            .filter(|s| s.workspace.entity_id() != id)
            .map(|s| (s.handle, s.workspace.clone()))
            .collect()
    }

    // ---- recent files and folders, the same in every window ----------------

    pub fn recent_files(cx: &App) -> Vec<PathBuf> {
        cx.global::<Windows>().recent_files.clone()
    }

    pub fn remember_file(path: &Path, cx: &mut App) {
        UiState::remember(&mut cx.global_mut::<Windows>().recent_files, path, RECENT_FILES);
        Self::sync_recent(cx);
    }

    pub fn remember_folder(path: &Path, cx: &mut App) {
        UiState::remember(&mut cx.global_mut::<Windows>().recent_folders, path, RECENT_FOLDERS);
        Self::sync_recent(cx);
    }

    pub fn forget_recent(path: &Path, cx: &mut App) {
        let this = cx.global_mut::<Windows>();
        this.recent_files.retain(|p| p != path);
        this.recent_folders.retain(|p| p != path);
        Self::sync_recent(cx);
    }

    pub fn clear_recent(cx: &mut App) {
        let this = cx.global_mut::<Windows>();
        this.recent_files.clear();
        this.recent_folders.clear();
        Self::sync_recent(cx);
    }

    /// File → Open Recent shows what the session remembers.
    fn sync_recent(cx: &mut App) {
        let this = cx.global::<Windows>();
        let (files, folders) = (this.recent_files.clone(), this.recent_folders.clone());
        crate::keys::RecentMenu::set(files, folders, cx);
    }

    // ---- opening windows ---------------------------------------------------

    /// Open a window for `record`, then `paths` in it. `status` goes in its
    /// status bar.
    pub fn open(record: Session, paths: Vec<PathBuf>, status: Option<String>, cx: &mut App) -> Option<AnyWindowHandle> {
        let bounds = match record.ui.window {
            Some(r) if r.width >= 300. && r.height >= 200. => {
                WindowBounds::Windowed(Bounds::new(point(px(r.x), px(r.y)), size(px(r.width), px(r.height))))
            }
            _ => WindowBounds::centered(None, size(px(1100.), px(780.)), cx),
        };
        let options = WindowOptions {
            window_bounds: Some(bounds),
            // No system title bar on macOS: the workspace draws its own top
            // bar with the traffic lights in it, and moves the window itself.
            // Linux and Windows keep the system's (with its window buttons)
            // until Washi draws its own there too.
            titlebar: Some(TitlebarOptions {
                title: (!cfg!(target_os = "macos")).then(|| crate::APP_NAME.into()),
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: cfg!(target_os = "macos").then(|| point(px(14.), px(13.))),
            }),
            app_owns_titlebar_drag: cfg!(target_os = "macos"),
            window_min_size: Some(size(px(480.), px(320.))),
            // Wayland app_id / X11 WM_CLASS: ties the window to dev.malikov.washi.desktop.
            app_id: Some(crate::APP_ID.into()),
            ..Default::default()
        };
        match gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Workspace::new(record, paths, status, window, cx))
        }) {
            Ok((handle, _)) => Some(handle),
            Err(e) => {
                eprintln!("washi: cannot open a window: {e}");
                None
            }
        }
    }

    /// A new window beside the one in front, showing its folder, with `tabs`
    /// and `paths` open (an empty tab if none). `folder` replaces the folder.
    pub fn open_new(tabs: Vec<TabRecord>, paths: Vec<PathBuf>, folder: Option<PathBuf>, cx: &mut App) {
        let mut ui = UiState::default();
        if let Some((_, workspace)) = Self::front(cx)
            && let Some(workspace) = workspace.upgrade()
        {
            let front = workspace.read(cx).window_ui();
            ui.sidebar_visible = front.sidebar_visible;
            ui.sidebar_width = front.sidebar_width;
            ui.sidebar_root = front.sidebar_root;
            ui.zoom = front.zoom;
            ui.window = front.window.map(|mut r| {
                // Down and right of it, clear of windows already there.
                let taken: Vec<(f32, f32)> = cx
                    .global::<Windows>()
                    .slots
                    .iter()
                    .filter_map(|s| s.record.ui.window.map(|w| (w.x, w.y)))
                    .collect();
                loop {
                    r.x += CASCADE;
                    r.y += CASCADE;
                    if !taken.iter().any(|&(x, y)| (x - r.x).abs() < 1. && (y - r.y).abs() < 1.) {
                        break r;
                    }
                }
            });
        }
        if let Some(folder) = folder {
            ui.sidebar_root = Some(folder);
            ui.sidebar_visible = true;
            ui.sidebar_tab = "files".into();
        }
        let record = Session { tabs, ui, ..Default::default() };
        if let Some(handle) = Self::open(record, paths, None, cx) {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
        }
    }

    /// The window and tab where file `path` is open, other than in window
    /// `except`.
    pub fn find_path(path: &Path, except: EntityId, cx: &App) -> Option<(AnyWindowHandle, Entity<Workspace>, usize)> {
        Self::others(except, cx).into_iter().find_map(|(handle, workspace)| {
            let workspace = workspace.upgrade()?;
            let ix = workspace.read(cx).tab_of(path, cx)?;
            Some((handle, workspace, ix))
        })
    }

    /// Bring window `handle` forward with tab `ix` shown.
    pub fn show_tab(handle: AnyWindowHandle, workspace: Entity<Workspace>, ix: usize, cx: &mut App) {
        let _ = handle.update(cx, |_, window, cx| {
            window.activate_window();
            workspace.update(cx, |workspace, cx| workspace.show_tab(ix, window, cx));
        });
    }
}
