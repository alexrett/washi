//! Hot exit: the open tabs and every unsaved text survive a quit, a crash
//! or `kill -9`, like Sublime Text.
//!
//! Layout of the session directory:
//!
//! ```text
//! session.json          the windows (each: tabs, active tab, UI state)
//! buffers/<id>.md       unsaved text of a tab (exists only while unsaved)
//! buffers/<id>.base.md  the file text that unsaved text was edited from
//! ```
//!
//! The rules that make it crash-safe:
//! - Every file is written atomically ([`crate::fsio::write_atomic`]).
//! - A tab's buffer is the truth: if `buffers/<id>.md` exists the tab is
//!   unsaved, whatever `session.json` says. So a crash between writing the
//!   buffer and writing `session.json` loses nothing.
//! - When a tab is saved, `session.json` is written before the buffer is
//!   removed, and buffers are only collected after a session loaded fine.
//! - If `session.json` is missing or unreadable, leftover buffers are
//!   offered back as recovered tabs instead of being deleted.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::fsio::write_atomic;

const SESSION_FILE: &str = "session.json";
const BUFFERS_DIR: &str = "buffers";
/// 2: several windows. 1 was the single window's [`Session`] at the top.
const VERSION: u32 = 2;

/// Where a caret was: the n-th text leaf of the document and a byte offset
/// in it. Block ids are not stable across launches; leaf order is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caret {
    pub leaf: usize,
    pub offset: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TabRecord {
    pub id: String,
    /// `None` for an untitled tab.
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub caret: Option<Caret>,
    #[serde(default)]
    pub scroll_y: f32,
    /// The tab shows the Markdown source instead of the WYSIWYG editor; its
    /// buffer then holds that source verbatim.
    #[serde(default)]
    pub source_mode: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// What a split window shows beside its active tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Beside {
    /// Another tab of the window (by id); `active_start` when the active
    /// tab is in the start pane.
    Tab { id: String, active_start: bool },
    /// The active tab's Markdown.
    Markdown,
    /// The active tab's PDF pages.
    Preview,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiState {
    pub zoom: f32,
    /// `None` follows the system appearance.
    pub dark: Option<bool>,
    pub sidebar_visible: bool,
    pub sidebar_root: Option<PathBuf>,
    /// "files" or "outline".
    pub sidebar_tab: String,
    pub sidebar_width: f32,
    pub window: Option<WindowRect>,
    /// Typewriter / zen mode: no chrome, caret line kept centered.
    pub typewriter: bool,
    /// Focus mode: every block but the caret's faded.
    pub focus_mode: bool,
    /// The assistant panel on the right.
    pub assistant_visible: bool,
    pub assistant_width: f32,
    /// Split view: what shows beside the active tab.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beside: Option<Beside>,
    /// The start pane's share of a split window.
    pub split: f32,
    /// File → Open Recent and Quick Open, newest first. Only in a version 1
    /// session: they are the app's now ([`AppSession`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recent_files: Vec<PathBuf>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recent_folders: Vec<PathBuf>,
}

/// How many recent files and folders are kept.
pub const RECENT_FILES: usize = 20;
pub const RECENT_FOLDERS: usize = 10;

impl UiState {
    /// Put `path` first in `list`, keeping at most `max`.
    pub fn remember(list: &mut Vec<PathBuf>, path: &std::path::Path, max: usize) {
        list.retain(|p| p != path);
        list.insert(0, path.to_path_buf());
        list.truncate(max);
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            dark: None,
            sidebar_visible: true,
            sidebar_root: None,
            sidebar_tab: "files".into(),
            sidebar_width: 240.0,
            window: None,
            typewriter: false,
            focus_mode: false,
            assistant_visible: false,
            assistant_width: 340.0,
            beside: None,
            split: 0.5,
            recent_files: Vec::new(),
            recent_folders: Vec::new(),
        }
    }
}

/// One window: its tabs and how it looks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Session {
    /// Only in a version 1 file, where this was the whole session.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub version: u32,
    pub tabs: Vec<TabRecord>,
    pub active: usize,
    #[serde(default)]
    pub ui: UiState,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Everything `session.json` holds: every window, and what they share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSession {
    pub version: u32,
    pub windows: Vec<Session>,
    /// The window that was in front.
    pub front: usize,
    /// File → Open Recent and Quick Open, newest first.
    pub recent_files: Vec<PathBuf>,
    pub recent_folders: Vec<PathBuf>,
}

impl Default for AppSession {
    fn default() -> Self {
        Self {
            version: VERSION,
            windows: Vec::new(),
            front: 0,
            recent_files: Vec::new(),
            recent_folders: Vec::new(),
        }
    }
}

impl AppSession {
    /// A version 1 session: its one window, and its recent lists moved up.
    fn from_window(mut window: Session) -> Self {
        let recent_files = std::mem::take(&mut window.ui.recent_files);
        let recent_folders = std::mem::take(&mut window.ui.recent_folders);
        window.version = 0;
        Self {
            windows: vec![window],
            recent_files,
            recent_folders,
            ..Default::default()
        }
    }

    /// Read either version.
    fn parse(bytes: &[u8]) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        if value.get("windows").is_some() {
            serde_json::from_value(value).ok()
        } else {
            serde_json::from_value::<Session>(value).ok().map(Self::from_window)
        }
    }
}

/// What [`SessionStore::load`] found.
#[derive(Debug, PartialEq)]
pub struct Loaded {
    pub session: AppSession,
    /// Buffers no tab refers to, found because `session.json` was missing
    /// or unreadable. They are returned as untitled tabs already appended to
    /// the first window; this lists their ids for the UI to mention.
    pub recovered: Vec<String>,
}

/// A tab as it should be reopened.
#[derive(Debug, PartialEq)]
pub struct RestoredText {
    /// The unsaved text, if the tab had any.
    pub unsaved: Option<String>,
    /// The file text the unsaved text was edited from, if stored.
    pub base: Option<String>,
}

pub struct SessionStore {
    dir: PathBuf,
}

impl SessionStore {
    /// `~/Library/Application Support/<app_id>/session` on macOS.
    pub fn default_dir(app_id: &str) -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join(app_id)
            .join("session")
    }

    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(dir.join(BUFFERS_DIR))?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A new tab id: time plus a counter, unique within and across runs.
    pub fn new_id() -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("{nanos:x}-{n:x}")
    }

    fn buffer_path(&self, id: &str) -> PathBuf {
        self.dir.join(BUFFERS_DIR).join(format!("{id}.md"))
    }

    fn base_path(&self, id: &str) -> PathBuf {
        self.dir.join(BUFFERS_DIR).join(format!("{id}.base.md"))
    }

    /// Read `session.json`. A missing or unreadable file gives an empty
    /// session plus any leftover buffers as recovered untitled tabs (an
    /// unreadable file is kept aside as `session.json.bad`).
    pub fn load(&self) -> Loaded {
        let path = self.dir.join(SESSION_FILE);
        let parsed = match fs::read(&path) {
            Ok(bytes) => match AppSession::parse(&bytes) {
                Some(session) => Some(session),
                None => {
                    let _ = fs::rename(&path, self.dir.join("session.json.bad"));
                    None
                }
            },
            Err(_) => None,
        };
        let mut session = parsed.clone().unwrap_or_default();
        session.version = VERSION;
        let mut recovered = Vec::new();
        if parsed.is_none() {
            for id in self.buffer_ids() {
                if session.windows.is_empty() {
                    session.windows.push(Session::default());
                }
                session.windows[0].tabs.push(TabRecord {
                    id: id.clone(),
                    ..Default::default()
                });
                recovered.push(id);
            }
        }
        for window in &mut session.windows {
            window.version = 0;
            if window.active >= window.tabs.len() {
                window.active = window.tabs.len().saturating_sub(1);
            }
        }
        if session.front >= session.windows.len() {
            session.front = session.windows.len().saturating_sub(1);
        }
        Loaded { session, recovered }
    }

    pub fn save(&self, session: &AppSession) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(session).map_err(io::Error::other)?;
        write_atomic(&self.dir.join(SESSION_FILE), &json)
    }

    /// The stored texts of a tab.
    pub fn restore(&self, id: &str) -> RestoredText {
        RestoredText {
            unsaved: fs::read_to_string(self.buffer_path(id)).ok(),
            base: fs::read_to_string(self.base_path(id)).ok(),
        }
    }

    /// Store a tab's unsaved text.
    pub fn write_buffer(&self, id: &str, text: &str) -> io::Result<()> {
        write_atomic(&self.buffer_path(id), text.as_bytes())
    }

    /// Store the file text a tab's unsaved text is edited from.
    pub fn write_base(&self, id: &str, text: &str) -> io::Result<()> {
        write_atomic(&self.base_path(id), text.as_bytes())
    }

    pub fn has_buffer(&self, id: &str) -> bool {
        self.buffer_path(id).exists()
    }

    /// Forget a tab's unsaved text (after a save, or when it is closed
    /// without saving). Call after writing a session that no longer needs it.
    pub fn remove_buffer(&self, id: &str) -> io::Result<()> {
        for path in [self.buffer_path(id), self.base_path(id)] {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// Ids of all stored buffers.
    pub fn buffer_ids(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.dir.join(BUFFERS_DIR)) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let id = name.strip_suffix(".md")?;
                (!id.ends_with(".base") && !id.starts_with('.')).then(|| id.to_string())
            })
            .collect();
        ids.sort();
        ids
    }

    /// Delete buffers of tabs that are in no window of `session`. Only call
    /// with a session that loaded and was restored successfully.
    pub fn collect_garbage(&self, session: &AppSession) {
        let keep: HashSet<&str> = session
            .windows
            .iter()
            .flat_map(|w| &w.tabs)
            .map(|t| t.id.as_str())
            .collect();
        for id in self.buffer_ids() {
            if !keep.contains(id.as_str()) {
                let _ = self.remove_buffer(&id);
            }
        }
        // Orphan bases (a base without its buffer is useless).
        if let Ok(entries) = fs::read_dir(self.dir.join(BUFFERS_DIR)) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if let Some(id) = name.strip_suffix(".base.md")
                    && !self.has_buffer(id)
                {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> SessionStore {
        let dir = std::env::temp_dir().join(format!("nw-session-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        SessionStore::open(dir).unwrap()
    }

    #[test]
    fn session_round_trip() {
        let store = temp_store("rt");
        let first = Session {
            tabs: vec![
                TabRecord {
                    id: "a".into(),
                    path: Some("/tmp/x.md".into()),
                    caret: Some(Caret { leaf: 3, offset: 7 }),
                    scroll_y: 120.0,
                    source_mode: true,
                },
                TabRecord {
                    id: "b".into(),
                    ..Default::default()
                },
            ],
            active: 1,
            ..Default::default()
        };
        let mut second = Session {
            tabs: vec![TabRecord {
                id: "c".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        second.ui.beside = Some(Beside::Tab { id: "c".into(), active_start: false });
        second.ui.split = 0.6;
        let session = AppSession {
            windows: vec![first, second],
            front: 1,
            recent_files: vec!["/tmp/x.md".into()],
            ..Default::default()
        };
        store.save(&session).unwrap();
        let loaded = store.load();
        assert_eq!(loaded.session, session);
        assert!(loaded.recovered.is_empty());
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn version_1_becomes_one_window() {
        let store = temp_store("v1");
        let v1 = r#"{
            "version": 1,
            "tabs": [{"id": "a", "path": "/tmp/x.md"}, {"id": "b"}],
            "active": 1,
            "ui": {"zoom": 1.2, "sidebar_root": "/tmp", "recent_files": ["/tmp/x.md"], "recent_folders": ["/tmp"]}
        }"#;
        fs::write(store.dir().join(SESSION_FILE), v1).unwrap();
        let loaded = store.load().session;
        assert_eq!(loaded.version, VERSION);
        assert_eq!(loaded.windows.len(), 1);
        let window = &loaded.windows[0];
        assert_eq!(window.tabs.len(), 2);
        assert_eq!(window.active, 1);
        assert_eq!(window.ui.zoom, 1.2);
        assert_eq!(window.ui.sidebar_root.as_deref(), Some(Path::new("/tmp")));
        assert!(window.ui.recent_files.is_empty());
        assert_eq!(loaded.recent_files, vec![PathBuf::from("/tmp/x.md")]);
        assert_eq!(loaded.recent_folders, vec![PathBuf::from("/tmp")]);
        // Written back as version 2, without the old fields in the window.
        store.save(&loaded).unwrap();
        let text = fs::read_to_string(store.dir().join(SESSION_FILE)).unwrap();
        assert!(text.contains("\"windows\""));
        assert!(!text.contains("\"version\": 1"));
        assert_eq!(store.load().session, loaded);
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn buffers_and_garbage() {
        let store = temp_store("gc");
        store.write_buffer("keep", "мой текст").unwrap();
        store.write_base("keep", "старый").unwrap();
        store.write_buffer("drop", "x").unwrap();
        store.write_base("orphan", "y").unwrap();
        assert_eq!(store.buffer_ids(), vec!["drop", "keep"]);
        store.write_buffer("other", "второе окно").unwrap();
        let window = |id: &str| Session {
            tabs: vec![TabRecord {
                id: id.into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let session = AppSession {
            windows: vec![window("keep"), window("other")],
            ..Default::default()
        };
        store.collect_garbage(&session);
        assert_eq!(store.buffer_ids(), vec!["keep", "other"]);
        assert_eq!(
            store.restore("keep"),
            RestoredText {
                unsaved: Some("мой текст".into()),
                base: Some("старый".into())
            }
        );
        assert!(!store.dir().join("buffers/orphan.base.md").exists());
        store.remove_buffer("keep").unwrap();
        assert_eq!(store.restore("keep"), RestoredText { unsaved: None, base: None });
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn corrupt_session_recovers_buffers() {
        let store = temp_store("bad");
        store.write_buffer("lost", "не потеряй меня").unwrap();
        fs::write(store.dir().join(SESSION_FILE), b"{ not json").unwrap();
        let loaded = store.load();
        assert_eq!(loaded.recovered, vec!["lost"]);
        assert_eq!(loaded.session.windows.len(), 1);
        assert_eq!(loaded.session.windows[0].tabs.len(), 1);
        assert_eq!(loaded.session.windows[0].tabs[0].path, None);
        assert!(store.dir().join("session.json.bad").exists());
        fs::remove_dir_all(store.dir()).unwrap();
    }

    #[test]
    fn ids_are_unique() {
        let ids: HashSet<String> = (0..1000).map(|_| SessionStore::new_id()).collect();
        assert_eq!(ids.len(), 1000);
    }
}
