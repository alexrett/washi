//! The app: a folder of notes, an open note, settings and search, with
//! sheets over them.

use crate::ui::Mirror as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Editor, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use note_core::fsio;

use crate::bar::{ContextChips, Find};
use crate::link::LinkSheet;
use crate::note::{Note, NoteEvent};
use crate::preview::Preview;
use crate::search::{SearchEvent, SearchView};
use crate::settings::{self, Prefs, Storage};
use crate::settings_view::{SettingsEvent, SettingsView};
use crate::ui;

/// Notes written on first launch, so there is something to try: Russian for
/// Russian, English for everyone else.
#[cfg(not(target_os = "android"))]
const WELCOME_RU: &str = include_str!("../samples/welcome.ru.md");
#[cfg(not(target_os = "android"))]
const WELCOME_EN: &str = include_str!("../samples/welcome.en.md");
// Android has no iCloud.
#[cfg(target_os = "android")]
const WELCOME_RU: &str = include_str!("../samples/welcome.android.ru.md");
#[cfg(target_os = "android")]
const WELCOME_EN: &str = include_str!("../samples/welcome.android.en.md");
const SAMPLES_RU: &[(&str, &str)] = &[
    ("Добро пожаловать.md", WELCOME_RU),
    ("Таблицы и списки.md", include_str!("../samples/tables.ru.md")),
];
const SAMPLES_EN: &[(&str, &str)] = &[
    ("Welcome.md", WELCOME_EN),
    ("Tables and Lists.md", include_str!("../samples/tables.en.md")),
];

#[cfg(target_os = "ios")]
pub fn run() {
    let app = gpui_platform::application().with_assets(crate::assets::Assets);
    start(app);
}

#[cfg(target_os = "android")]
pub fn run_android(android_app: android_activity::AndroidApp) {
    // Notes are typed on the on-screen keyboard (gpui-android's default is off).
    gpui_android::set_on_screen_keyboard_enabled(true);
    // MainActivity gathers the system's CA certificates into one PEM file.
    if let Some(file) = std::env::var_os("SSL_CERT_FILE") {
        match std::fs::read(&file).map_err(|e| e.to_string()).and_then(|pem| {
            gitsync::use_certificates(&pem).map_err(|e| e.to_string())
        }) {
            Ok(count) => log::info!("git: {count} CA certificates"),
            Err(error) => log::error!("git certificates: {error}"),
        }
    }
    start(gpui_android::application(android_app, crate::assets::Assets));
}

fn start(app: Application) {
    app.with_http_client(washi_shared::http::Client::new())
        .run(|cx| {
            gpui_kit::init(cx);
            markdown_editor::init(cx);
            Prefs::init(cx);
            crate::sync::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                settings::apply(window, cx);
                // After `apply`, so the samples come in the app's language.
                seed(&settings::local_dir());
                cx.new(|cx| Washi::new(window, cx))
            })
            .expect("window");
            cx.activate(true);
        });
}

fn seed(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let marker = settings::support_dir().join(".seeded");
    if marker.exists() {
        return;
    }
    let empty = std::fs::read_dir(dir).map(|mut d| d.next().is_none()).unwrap_or(true);
    if empty {
        let samples = if l10n::language() == "ru" { SAMPLES_RU } else { SAMPLES_EN };
        for (name, text) in samples {
            let _ = fsio::write_atomic(&dir.join(name), text.as_bytes());
        }
    }
    let _ = fsio::write_atomic(&marker, b"");
}

/// The folder notes live in now.
pub fn storage_root(cx: &App) -> PathBuf {
    let prefs = Prefs::get(cx);
    match prefs.mobile.storage {
        Storage::Local => settings::local_dir(),
        Storage::ICloud => crate::sync::icloud_dir(cx).unwrap_or_else(settings::local_dir),
        Storage::Git => prefs.git_dir().filter(|d| d.is_dir()).unwrap_or_else(settings::local_dir),
    }
}

/// A row of the folder list.
pub struct Entry {
    pub path: PathBuf,
    pub title: String,
    pub preview: String,
    pub modified: SystemTime,
    pub folder: bool,
    /// Notes inside, for a folder.
    pub count: usize,
}

fn is_note(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "md" | "markdown" | "txt"))
}

/// Every folder under `root` (itself first), with its depth: where a note
/// can go. Hidden folders and `assets` are left out.
pub fn all_folders(root: &Path) -> Vec<(PathBuf, usize)> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<(PathBuf, usize)>) {
        out.push((dir.to_path_buf(), depth));
        let Ok(read) = std::fs::read_dir(dir) else { return };
        let mut children: Vec<PathBuf> = read
            .flatten()
            .filter(|item| {
                let name = item.file_name().to_string_lossy().into_owned();
                !name.starts_with('.') && name != "assets" && item.path().is_dir()
            })
            .map(|item| item.path())
            .collect();
        children.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        for child in children {
            if out.len() < 500 {
                walk(&child, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, 0, &mut out);
    out
}

/// Relative paths a note points at (pictures, attachments): Markdown
/// destinations and `src` attributes that are not web addresses, anchors
/// or paths outside the note's folder.
fn local_files(markdown: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut take = |raw: &str| {
        let raw = raw.trim();
        let raw = raw.strip_prefix('<').and_then(|r| r.strip_suffix('>')).unwrap_or(raw);
        let path = raw.split(['#', '?']).next().unwrap_or_default();
        let path = percent_decode(path);
        if !path.is_empty()
            && !path.contains(':')
            && !path.starts_with('/')
            && !path.split('/').any(|part| part == "..")
            && !found.contains(&path)
        {
            found.push(path);
        }
    };
    let mut rest = markdown;
    while let Some(i) = rest.find("](") {
        rest = &rest[i + 2..];
        let end = if rest.starts_with('<') {
            rest.find('>').map(|e| e + 1)
        } else {
            rest.find([')', ' ', '\n'])
        };
        take(&rest[..end.unwrap_or(rest.len())]);
    }
    let mut rest = markdown;
    while let Some(i) = rest.find("src=\"") {
        rest = &rest[i + 5..];
        take(&rest[..rest.find('"').unwrap_or(rest.len())]);
    }
    found
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = text.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

fn list_folder(dir: &Path) -> Vec<Entry> {
    let mut folders = Vec::new();
    let mut notes = Vec::new();
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    for item in read.flatten() {
        let path = item.path();
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "assets" {
            continue;
        }
        let modified = item.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        if path.is_dir() {
            let count = note_core::search::notes_in(&path, 999).len();
            folders.push(Entry { path, title: name, preview: String::new(), modified, folder: true, count });
        } else if is_note(&path) {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let preview = text
                .lines()
                .map(plain_line)
                .filter(|l| !l.is_empty() && *l != title && !l.starts_with("---") && !l.starts_with('|') && !l.starts_with("```"))
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            notes.push(Entry { path, title, preview, modified, folder: false, count: 0 });
        }
    }
    folders.sort_by_key(|e| e.title.to_lowercase());
    notes.sort_by(|a, b| b.modified.cmp(&a.modified));
    folders.extend(notes);
    folders
}

/// A line of Markdown as the list shows it: without heading, list and quote
/// marks or emphasis, links reduced to their text.
pub fn plain_line(line: &str) -> String {
    let mut l = line.trim();
    loop {
        let before = l;
        l = l.trim_start_matches(['#', '>']).trim_start();
        for mark in ["- [ ] ", "- [x] ", "- ", "* ", "+ "] {
            l = l.strip_prefix(mark).unwrap_or(l);
        }
        if let Some((n, rest)) = l.split_once(". ")
            && !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
        {
            l = rest;
        }
        if l == before {
            break;
        }
    }
    let mut out = String::with_capacity(l.len());
    let mut chars = l.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' | '_' | '`' | '~' | '$' => {}
            // `==highlight==` marks; a lone `=` (in a formula) stays.
            '=' if chars.peek() == Some(&'=') => {
                chars.next();
            }
            // `[text](url)`: keep the text, drop the target.
            ']' if chars.peek() == Some(&'(') => {
                for c in chars.by_ref() {
                    if c == ')' {
                        break;
                    }
                }
            }
            '[' | ']' | '!' => {}
            // `\-`, `\*`…: the character itself.
            '\\' => out.extend(chars.next()),
            c => out.push(c),
        }
    }
    out.trim().to_string()
}

/// The split as it was left, in `state.json` beside the settings: a wide
/// screen opens it again at launch. Paths are relative to the notes' root
/// (the app's container moves between installs).
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct SplitState {
    /// The note written in.
    note: PathBuf,
    /// "note", "source" or "preview".
    kind: String,
    /// The note beside it, for "note".
    other: Option<PathBuf>,
    /// Whether the note written in is in the start pane (two notes).
    active_first: bool,
    /// The start pane's share of the width, without a fold.
    share: f32,
}

impl SplitState {
    fn path() -> PathBuf {
        settings::support_dir().join("state.json")
    }

    fn load() -> Option<Self> {
        serde_json::from_slice(&std::fs::read(Self::path()).ok()?).ok()
    }
}

/// The narrowest a pane of a split gets, as a share of the screen.
const SHARE_MIN: f32 = 0.25;
/// How wide the line between the panes is to a finger.
const HANDLE_WIDTH: Pixels = px(44.);
/// A finger that moves less than this on the line taps it.
const TAP_SLOP: Pixels = px(8.);
/// Two taps on the line this close together halve the screen again.
const DOUBLE_TAP: Duration = Duration::from_millis(400);

/// A screen set up at launch for a store screenshot (see `play_scene`).
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct Scene {
    /// A folder to show, relative to the notes' root.
    folder: Option<String>,
    /// A note to open, relative to the notes' root.
    note: Option<String>,
    /// "settings", "git" or "search".
    page: Option<String>,
    /// What to search for on the search page.
    search: Option<String>,
    /// "insert", "headings", "outline" or "note".
    sheet: Option<String>,
    /// On a tablet: whether the note list shows beside the note.
    sidebar: Option<bool>,
}

/// What covers the screen from the bottom.
pub enum Sheet {
    /// The open note's actions.
    NoteMenu,
    /// A row's actions in the folder list.
    EntryMenu(PathBuf),
    /// Paragraph or heading level.
    Headings,
    /// Table, code, math, rule, picture.
    Insert,
    /// The note's headings, to jump to.
    Outline,
    Link(Entity<LinkSheet>),
    CodeLanguage(Entity<washi_shared::code_lang::LangPicker>),
    /// A name to type: a new folder, or a new name for `path`.
    Name { input: Entity<InputState>, rename: Option<PathBuf> },
    /// Delete `path` (asked first).
    Delete(PathBuf),
    /// Pick a folder to move `path` into.
    Move(PathBuf),
    /// The list's buttons, when the iPhone Duo's rail has no room for all.
    ListMenu,
}

pub enum Page {
    List,
    Note,
    Settings(Entity<SettingsView>),
    Search(Entity<SearchView>),
}

/// Split view on a wide screen: what shows beside the note being written,
/// where the list would be.
pub enum Beside {
    /// The list, to pick the note to open beside this one.
    Pick,
    /// A second note. The open note (`Washi::note`) is the one written in,
    /// in the start pane when `active_first`.
    Note { other: Entity<Note>, active_first: bool },
    /// The note's Markdown, edited on either side.
    Source,
    /// The pages the note's PDF export would have.
    Preview(Entity<Preview>),
}

/// What the note menu offers to open beside the note.
#[derive(Clone, Copy)]
pub enum BesideKind {
    Note,
    Source,
    Preview,
}

pub struct Washi {
    pub root: PathBuf,
    pub dir: PathBuf,
    pub entries: Vec<Entry>,
    pub note: Option<Entity<Note>>,
    /// Notes left by following links: Back returns to them.
    pub history: Vec<PathBuf>,
    /// On a tablet: whether the note list shows beside the note.
    pub sidebar: bool,
    pub page: Page,
    /// On a wide screen: what shows beside the note instead of the list.
    pub beside: Option<Beside>,
    /// The start pane's share of a split without a fold.
    split_share: f32,
    /// A finger is on the line between the panes: the share when it came
    /// down.
    split_drag: Option<f32>,
    /// When the line was last tapped.
    split_tapped: Option<Instant>,
    pub sheet: Option<Sheet>,
    pub find: Option<Find>,
    pub chips: ContextChips,
    /// Where typing last left the caret: the word there is still being
    /// written, so it gets no spelling chip until the caret moves away.
    typed_at: Option<markdown_editor::BlockPosition>,
    pub completion: Option<washi_shared::complete::Completion>,
    notes_cache: Option<Vec<PathBuf>>,
    toast: Option<SharedString>,
    toast_task: Option<Task<()>>,
    list_scroll: ScrollHandle,
    note_subscription: Option<Subscription>,
    pub(crate) _subscriptions: Vec<Subscription>,
}

impl Washi {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root = storage_root(cx);
        let subscriptions = vec![
            cx.observe_window_appearance(window, |_, window, cx| settings::apply(window, cx)),
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    // Back from another app: files may have changed (Files,
                    // iCloud), and a git clone syncs.
                    this.follow_root(window, cx);
                    this.refresh(cx);
                    crate::sync::sync_if_auto(cx);
                } else {
                    for note in this.open_notes() {
                        note.update(cx, |n, cx| n.save_now(cx));
                    }
                    this.remember_split(cx);
                }
            }),
            // Settings › Keep Notes, a clone or a disconnect may move the notes.
            cx.observe_global_in::<Prefs>(window, |this, window, cx| this.follow_root(window, cx)),
            cx.observe_global_in::<washi_shared::git::Hub>(window, |this, window, cx| {
                // A sync may have changed files: the list and a clean note follow.
                this.follow_root(window, cx);
                this.refresh(cx);
                for note in this.open_notes() {
                    note.update(cx, |n, cx| n.reload_if_clean(cx));
                }
                if let Some(message) = crate::sync::SyncState::take_message(cx) {
                    this.show_toast(message, cx);
                }
            }),
        ];
        #[cfg(target_os = "android")]
        {
            // Android's Back: the same steps as the back buttons on screen.
            let mut presses = gpui_android::back_presses();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt as _;
                while presses.next().await.is_some() {
                    if this.update_in(cx, |this, window, cx| this.go_back(window, cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        cx.defer_in(window, |this, window, cx| {
            this.restore_split(window, cx);
            this.play_scene(window, cx);
        });
        Self {
            entries: list_folder(&root),
            dir: root.clone(),
            root,
            note: None,
            history: Vec::new(),
            sidebar: true,
            page: Page::List,
            beside: None,
            split_share: 0.5,
            split_drag: None,
            split_tapped: None,
            sheet: None,
            find: None,
            chips: ContextChips::default(),
            typed_at: None,
            completion: None,
            notes_cache: None,
            toast: None,
            toast_task: None,
            list_scroll: ScrollHandle::new(),
            note_subscription: None,
            _subscriptions: subscriptions,
        }
    }

    /// Open the screen `.screenshot-scene.json` in the support folder names:
    /// how `scripts/store-screenshots.sh` sets up each store screenshot.
    /// Without the file (always, in normal use) nothing happens.
    fn play_scene(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(bytes) = std::fs::read(settings::support_dir().join(".screenshot-scene.json")) else {
            return;
        };
        let scene: Scene = match serde_json::from_slice(&bytes) {
            Ok(scene) => scene,
            Err(error) => {
                log::warn!("screenshot scene: {error}");
                return;
            }
        };
        if let Some(sidebar) = scene.sidebar {
            self.sidebar = sidebar;
        }
        if let Some(folder) = scene.folder {
            self.open_folder(self.root.join(folder), cx);
        }
        if let Some(note) = scene.note {
            self.open_note(self.root.join(note), window, cx);
        }
        match scene.page.as_deref() {
            Some("settings") => self.open_settings(window, cx),
            Some("git") => {
                self.open_settings(window, cx);
                if let Page::Settings(view) = &self.page {
                    view.update(cx, |view, cx| view.open_git(window, cx));
                }
            }
            Some("search") => {
                self.open_search(window, cx);
                if let (Page::Search(view), Some(query)) = (&self.page, scene.search) {
                    view.update(cx, |view, cx| view.set_query(&query, window, cx));
                }
                window.blur(cx);
            }
            _ => {}
        }
        self.sheet = match scene.sheet.as_deref() {
            Some("insert") => Some(Sheet::Insert),
            Some("headings") => Some(Sheet::Headings),
            Some("outline") => Some(Sheet::Outline),
            Some("note") => Some(Sheet::NoteMenu),
            _ => self.sheet.take(),
        };
        cx.notify();
    }

    /// The notes moved to another folder: the notes open belong to the old
    /// one, so they are saved there and closed, and the list shows the new.
    fn follow_root(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if storage_root(cx) == self.root {
            return;
        }
        self.close_beside(window, cx);
        if let Some(note) = self.note.take() {
            note.update(cx, |n, cx| n.save_now(cx));
        }
        self.note_subscription = None;
        self.history.clear();
        self.find = None;
        self.completion = None;
        if matches!(self.page, Page::Note) {
            self.page = Page::List;
            self.sheet = None;
            window.blur(cx);
        }
        self.refresh(cx);
    }

    /// Read the folder again (and the storage root, if it changed).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let root = storage_root(cx);
        if root != self.root {
            self.root = root.clone();
            self.dir = root;
        }
        if !self.dir.is_dir() {
            self.dir = self.root.clone();
        }
        self.entries = list_folder(&self.dir);
        self.notes_cache = None;
        cx.notify();
    }

    pub fn show_toast(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.toast = Some(message.into());
        self.toast_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(2800)).await;
            let _ = this.update(cx, |this, cx| {
                this.toast = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    // ---- notes ----------------------------------------------------------------

    pub fn open_note(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        // Already open in the other pane: write there instead.
        if let Some(Beside::Note { other, .. }) = &self.beside
            && other.read(cx).path == path
        {
            self.activate_other(window, cx);
            return;
        }
        if let Some(old) = self.note.take() {
            old.update(cx, |n, cx| n.save_now(cx));
        }
        let note = cx.new(|cx| Note::open(path, window, cx));
        self.set_note(note.clone(), window, cx);
        self.page = Page::Note;
        // What shows beside the note follows it.
        match &self.beside {
            Some(Beside::Source) => note.update(cx, |n, cx| n.open_mirror(window, cx)),
            Some(Beside::Preview(preview)) => preview.update(cx, |p, cx| p.set_note(note.clone(), cx)),
            _ => {}
        }
    }

    /// Make `note` the one being written in.
    fn set_note(&mut self, note: Entity<Note>, window: &mut Window, cx: &mut Context<Self>) {
        self.find = None;
        self.completion = None;
        self.sheet = None;
        self.note_subscription = Some(cx.subscribe_in(&note, window, Self::on_note_event));
        self.note = Some(note);
        self.chips = ContextChips::default();
        cx.notify();
    }

    /// The notes open: the one written in, and the one beside it.
    fn open_notes(&self) -> Vec<Entity<Note>> {
        let other = match &self.beside {
            Some(Beside::Note { other, .. }) => Some(other.clone()),
            _ => None,
        };
        self.note.iter().cloned().chain(other).collect()
    }

    // ---- split view -------------------------------------------------------------

    /// Whether the screen is split: the note and what is beside it.
    pub(crate) fn split_shown(&self, window: &Window) -> bool {
        self.beside.is_some() && self.note.is_some() && ui::is_wide(window) && matches!(self.page, Page::Note | Page::List)
    }

    /// Open the list, the note's Markdown or its export beside the note.
    pub fn open_beside(&mut self, kind: BesideKind, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        let Some(note) = self.note.clone() else { return };
        self.close_beside(window, cx);
        window.blur(cx);
        self.beside = Some(match kind {
            BesideKind::Note => Beside::Pick,
            BesideKind::Source => {
                note.update(cx, |n, cx| n.open_mirror(window, cx));
                Beside::Source
            }
            BesideKind::Preview => Beside::Preview(cx.new(|cx| Preview::new(note, window, cx))),
        });
        cx.notify();
    }

    /// Back to one note.
    pub fn close_beside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.beside.take() {
            Some(Beside::Note { other, .. }) => other.update(cx, |n, cx| n.save_now(cx)),
            Some(Beside::Source) => {
                if let Some(note) = self.note.clone() {
                    note.update(cx, |n, cx| n.close_mirror(cx));
                }
            }
            Some(Beside::Preview(preview)) => preview.update(cx, |p, _| p.release(window)),
            Some(Beside::Pick) | None => {}
        }
        cx.notify();
    }

    /// The note picked in the list beside: it opens there, to be written in.
    fn open_beside_note(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.note.clone() else { return };
        if current.read(cx).path == path {
            return;
        }
        current.update(cx, |n, cx| n.save_now(cx));
        let picked = cx.new(|cx| Note::open(path, window, cx));
        self.history.clear();
        self.set_note(picked, window, cx);
        self.beside = Some(Beside::Note { other: current, active_first: true });
    }

    /// The other note becomes the one written in (a tap on its pane).
    fn activate_other(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Beside::Note { other, active_first }) = self.beside.take() else { return };
        let Some(current) = self.note.clone() else {
            self.beside = Some(Beside::Note { other, active_first });
            return;
        };
        current.update(cx, |n, cx| n.save_now(cx));
        // Links followed belong to the note they were followed in.
        self.history.clear();
        self.set_note(other, window, cx);
        self.beside = Some(Beside::Note { other: current, active_first: !active_first });
    }

    /// The note written in went away (deleted, or Back with nowhere to go):
    /// the note beside it, if any, takes the whole screen.
    fn promote_other(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.beside.take() {
            Some(Beside::Note { other, .. }) => {
                self.history.clear();
                self.set_note(other, window, cx);
                self.page = Page::Note;
                true
            }
            beside => {
                self.beside = beside;
                self.close_beside(window, cx);
                false
            }
        }
    }

    /// Keep the split for the next launch (the app may not come back from
    /// the background); without one, forget it.
    fn remember_split(&self, cx: &App) {
        let relative = |note: &Entity<Note>| note.read(cx).path.strip_prefix(&self.root).ok().map(Path::to_path_buf);
        let state = match (&self.note, &self.beside) {
            (Some(note), Some(beside)) => {
                let (kind, other, active_first) = match beside {
                    Beside::Note { other, active_first } => ("note", relative(other), *active_first),
                    Beside::Source => ("source", None, true),
                    Beside::Preview(_) => ("preview", None, true),
                    Beside::Pick => ("", None, true),
                };
                relative(note).filter(|_| !kind.is_empty()).map(|note| SplitState {
                    note,
                    kind: kind.into(),
                    other,
                    active_first,
                    share: self.split_share,
                })
            }
            _ => None,
        };
        let path = SplitState::path();
        match state.and_then(|s| serde_json::to_vec_pretty(&s).ok()) {
            Some(json) => {
                // Not there before the settings are first saved.
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = fsio::write_atomic(&path, &json) {
                    log::warn!("split state: {e}");
                }
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }

    /// At launch on a wide screen: the split left last time, if its notes
    /// are still there.
    fn restore_split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = SplitState::load() else { return };
        if state.share.is_finite() {
            self.split_share = state.share.clamp(SHARE_MIN, 1. - SHARE_MIN);
        }
        let note = self.root.join(&state.note);
        if !ui::is_wide(window) || state.note.as_os_str().is_empty() || !note.is_file() {
            return;
        }
        let other = state.other.map(|other| self.root.join(other)).filter(|other| other.is_file() && *other != note);
        match (state.kind.as_str(), other) {
            ("note", Some(other)) => {
                self.open_note(note, window, cx);
                let other = cx.new(|cx| Note::open(other, window, cx));
                self.beside = Some(Beside::Note { other, active_first: state.active_first });
            }
            ("source", _) => {
                self.open_note(note, window, cx);
                self.open_beside(BesideKind::Source, window, cx);
            }
            ("preview", _) => {
                self.open_note(note, window, cx);
                self.open_beside(BesideKind::Preview, window, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// A finger on the line between the panes, in a row `bounds` wide: it
    /// moves the line, and two taps halve the screen again.
    fn drag_split(&mut self, event: &TouchDragEvent, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let Some(from) = self.split_drag else { return };
        let width = f32::from(bounds.size.width);
        let moved = event.position - event.start_position;
        let dx = f32::from(if ui::rtl() { -moved.x } else { moved.x });
        match event.phase {
            TouchPhase::Started => {}
            TouchPhase::Moved if width > 0. => {
                self.split_share = (from + dx / width).clamp(SHARE_MIN, 1. - SHARE_MIN);
            }
            TouchPhase::Moved => {}
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.split_drag = None;
                let tap = event.phase == TouchPhase::Ended && moved.x.abs() < TAP_SLOP && moved.y.abs() < TAP_SLOP;
                if !tap {
                    self.split_tapped = None;
                } else if self.split_tapped.take().is_some_and(|at| at.elapsed() < DOUBLE_TAP) {
                    self.split_share = 0.5;
                } else {
                    self.split_tapped = Some(Instant::now());
                }
            }
        }
        cx.notify();
    }

    /// Whether the open note's pane is the one beside the Duo's status
    /// column (its bars then run on under the column).
    pub(crate) fn note_by_rail(&self, window: &Window) -> bool {
        let Some(slot) = ui::bar_slots(window).side else {
            return false;
        };
        if self.rail_by_sidebar(window) {
            return false;
        }
        if !self.split_shown(window) {
            return true;
        }
        let on_right = slot.center().x > window.viewport_size().width / 2.;
        // The start pane is on the right in Arabic and Hebrew.
        let first = matches!(self.beside, Some(Beside::Note { active_first: true, .. }));
        first == (on_right == ui::rtl())
    }

    fn on_note_event(&mut self, note: &Entity<Note>, event: &NoteEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            NoteEvent::Edited => {
                if let Some(find) = self.find.as_mut() {
                    let editor = note.read(cx).editor.clone();
                    find.status = editor.update(cx, |e, _| e.search_status());
                }
                note.update(cx, |n, cx| n.refresh_mirror(window, cx));
            }
            NoteEvent::Typed => {
                self.typed_at = note.read(cx).editor.read(cx).model().caret();
                self.update_completion(true, cx);
            }
            NoteEvent::CaretMoved => {
                self.update_completion(false, cx);
                let caret = note.read(cx).editor.read(cx).model().caret();
                let typing = caret.is_some() && caret == self.typed_at;
                self.chips = ContextChips::read(note, typing, cx);
                self.sync_chips_height(note, cx);
                cx.notify();
            }
            NoteEvent::FollowLink(url) => self.follow_link(url.to_string(), window, cx),
            NoteEvent::EditLink => self.edit_link(window, cx),
            NoteEvent::CompletionKey(key) => self.completion_key(*key, window, cx),
            NoteEvent::Focus | NoteEvent::Blur => cx.notify(),
        }
    }

    /// A new, empty note in the folder shown, opened with the caret in it.
    pub fn new_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let base = t("mobile.new_note");
        let name = (1..)
            .map(|n| if n == 1 { format!("{base}.md") } else { format!("{base} {n}.md") })
            .find(|n| !self.dir.join(n).exists())
            .unwrap_or_default();
        let path = self.dir.join(name);
        if let Err(e) = fsio::write_atomic(&path, b"") {
            self.show_toast(tf("status.save_failed", &[("error", &e)]), cx);
            return;
        }
        self.history.clear();
        self.open_note(path, window, cx);
        if let Some(note) = self.note.clone() {
            Note::focus(&note, window, cx);
        }
    }

    /// Back from the note: to the note a link left, or to the list.
    pub fn close_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A link's trail goes back first; then the note beside takes over.
        if self.history.is_empty() && matches!(self.beside, Some(Beside::Note { .. })) {
            if let Some(note) = self.note.take() {
                note.update(cx, |n, cx| n.save_now(cx));
            }
            self.promote_other(window, cx);
            window.blur(cx);
            return;
        }
        if self.history.is_empty() {
            self.close_beside(window, cx);
        }
        if let Some(note) = self.note.take() {
            note.update(cx, |n, cx| n.save_now(cx));
            // An empty note nobody wrote in is not kept.
            let (path, empty) = {
                let n = note.read(cx);
                (n.path.clone(), n.file_text(cx).trim().is_empty())
            };
            if empty && self.history.is_empty() {
                let _ = std::fs::remove_file(&path);
            }
        }
        self.note_subscription = None;
        self.find = None;
        self.completion = None;
        self.sheet = None;
        window.blur(cx);
        if let Some(previous) = self.history.pop() {
            self.open_note(previous, window, cx);
            // Opening pushes nothing; keep the rest of the trail.
            return;
        }
        self.page = Page::List;
        self.refresh(cx);
        crate::sync::sync_if_auto(cx);
    }

    /// Whether Back has somewhere to go: a sheet or find bar to close, a page
    /// to leave, a folder to go up from.
    #[cfg(target_os = "android")]
    pub fn can_go_back(&self) -> bool {
        self.sheet.is_some() || self.find.is_some() || self.beside.is_some() || !matches!(self.page, Page::List) || self.dir != self.root
    }

    /// Where leaving Settings or Search lands: the open note if there is
    /// one (a wide screen keeps it beside the list, and a foldable folded
    /// shut must still show it), else the list.
    fn page_below(&self) -> Page {
        if self.note.is_some() { Page::Note } else { Page::List }
    }

    /// One step back, as Android's Back gesture asks.
    #[cfg(target_os = "android")]
    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.is_some() {
            self.close_sheet(window, cx);
        } else if self.find.is_some() {
            self.close_find(window, cx);
        } else if self.split_shown(window) {
            self.close_beside(window, cx);
        } else {
            match &self.page {
                Page::Note => self.close_note(window, cx),
                Page::Settings(view) => view.clone().update(cx, |view, cx| view.back(window, cx)),
                Page::Search(_) => {
                    self.page = self.page_below();
                    window.blur(cx);
                }
                Page::List => self.folder_up(cx),
            }
        }
        cx.notify();
    }

    pub fn open_folder(&mut self, dir: PathBuf, cx: &mut Context<Self>) {
        self.dir = dir;
        self.entries = list_folder(&self.dir);
        self.list_scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    fn folder_up(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.dir.parent().filter(|_| self.dir != self.root) {
            let parent = parent.to_path_buf();
            self.open_folder(parent, cx);
        }
    }

    pub fn ask_name(&mut self, rename: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let current = rename
            .as_deref()
            .map(|p| if p.is_dir() { p.file_name() } else { p.file_stem() })
            .and_then(|n| n.map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t("mobile.name_placeholder")).default_value(current)
        });
        let sub = cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.apply_name(window, cx);
            }
        });
        self._subscriptions.push(sub);
        // Starts the caret blink too: a bare window.focus leaves it to a
        // listener that only fires once the field has been drawn.
        input.update(cx, |input, cx| input.focus(window, cx));
        // Typing replaces the old name.
        input.update(cx, |i, cx| i.select_all(window, cx));
        self.sheet = Some(Sheet::Name { input, rename });
        cx.notify();
    }

    pub(crate) fn apply_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Sheet::Name { input, rename }) = self.sheet.take() else { return };
        let name = input.read(cx).value().trim().replace(['/', ':'], "-");
        window.blur(cx);
        if name.is_empty() {
            cx.notify();
            return;
        }
        let result = match rename {
            None => std::fs::create_dir(self.dir.join(&name)).map(|_| None),
            Some(path) => {
                let target = if path.is_dir() {
                    path.with_file_name(&name)
                } else {
                    let ext = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_else(|| "md".into());
                    path.with_file_name(format!("{name}.{ext}"))
                };
                if target.exists() && target != path {
                    Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, t("mobile.name_taken")))
                } else {
                    match self.note.clone().filter(|n| n.read(cx).path == path) {
                        Some(note) => note.update(cx, |n, cx| n.rename(target.clone(), cx)).map(|_| Some(target)),
                        None => std::fs::rename(&path, &target).map(|_| Some(target)),
                    }
                }
            }
        };
        if let Err(e) = result {
            self.show_toast(tf("status.failed", &[("error", &e)]), cx);
        }
        self.refresh(cx);
    }

    /// Move a note or folder into `dest`. A note's pictures (relative
    /// links such as `assets/x.png`) are copied along, so they still show.
    pub fn move_entry(&mut self, path: PathBuf, dest: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        window.blur(cx);
        let Some(name) = path.file_name() else { return };
        let target = dest.join(name);
        if target == path {
            cx.notify();
            return;
        }
        let result = if target.exists() {
            Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, t("mobile.name_taken")))
        } else {
            if path.is_file()
                && let (Some(from), Ok(text)) = (path.parent(), std::fs::read_to_string(&path))
            {
                for link in local_files(&text) {
                    let (source, copy) = (from.join(&link), dest.join(&link));
                    if source.is_file() && !copy.exists() {
                        if let Some(parent) = copy.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::copy(&source, &copy);
                    }
                }
            }
            match self.note.clone().filter(|n| n.read(cx).path == path) {
                Some(note) => note.update(cx, |n, cx| n.rename(target.clone(), cx)),
                None => std::fs::rename(&path, &target),
            }
        };
        match result {
            Ok(()) => {
                let folder = dest.strip_prefix(&self.root).ok().filter(|p| !p.as_os_str().is_empty());
                let shown = folder.map_or_else(|| t("mobile.notes").to_string(), |p| p.to_string_lossy().into_owned());
                self.show_toast(tf("mobile.moved", &[("folder", &shown)]), cx);
            }
            Err(e) => self.show_toast(tf("status.failed", &[("error", &e)]), cx),
        }
        self.refresh(cx);
    }

    pub fn delete(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        let open = self.note.as_ref().is_some_and(|n| n.read(cx).path == path);
        if open {
            self.note = None;
            self.note_subscription = None;
            self.history.clear();
            self.page = Page::List;
            window.blur(cx);
            self.promote_other(window, cx);
        }
        let result = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        if let Err(e) = result {
            self.show_toast(tf("status.failed", &[("error", &e)]), cx);
        }
        self.refresh(cx);
    }

    // ---- links ------------------------------------------------------------------

    /// A link the user chose to follow: web pages in Safari, other notes
    /// here (at their `#heading`), headings and footnotes in this note.
    pub fn follow_link(&mut self, url: String, window: &mut Window, cx: &mut Context<Self>) {
        use note_core::links::{Target, resolve};
        let Some(note) = self.note.clone() else { return };
        let dir = note.read(cx).dir();
        if let Some(inner) = url.strip_prefix("wiki:") {
            let Some((_, link)) = note_core::links::wiki_links(&format!("[[{inner}]]")).into_iter().next() else { return };
            if link.target.is_empty() {
                if let Some(heading) = link.heading {
                    self.go_to_heading(&note, &heading, cx);
                }
                return;
            }
            let path = match note_core::links::find_note(&link.target, dir.as_deref(), Some(&self.root)) {
                Some(path) => path,
                // No such note yet: make it next to this one, as wiki apps do.
                None => match dir.as_deref().map(|d| note_core::links::new_note_path(d, &link.target)) {
                    Some(Ok(path)) => {
                        self.show_toast(tf("status.wiki_created", &[("name", &link.target)]), cx);
                        path
                    }
                    Some(Err(e)) => return self.show_toast(tf("status.open_failed", &[("error", &e)]), cx),
                    None => return,
                },
            };
            self.open_linked(path, link.heading, window, cx);
            return;
        }
        match resolve(&url, dir.as_deref()) {
            Target::Web(url) => cx.open_url(&url),
            Target::Heading(heading) if url.starts_with("#fn-") => {
                let label = url["#fn-".len()..].to_string();
                let editor = note.read(cx).editor.clone();
                if !editor.update(cx, |e, cx| e.select_footnote(&label, cx)) {
                    self.go_to_heading(&note, &heading, cx);
                }
            }
            Target::Heading(heading) => self.go_to_heading(&note, &heading, cx),
            Target::File { path, .. } if !path.exists() => {
                self.show_toast(tf("status.link_missing", &[("path", &path.display())]), cx);
            }
            Target::File { path, heading } if is_note(&path) => self.open_linked(path, heading, window, cx),
            // Pictures and other files: Quick Look, Files, other apps.
            Target::File { path, .. } => crate::ios::share_files(&[path]),
        }
    }

    fn open_linked(&mut self, path: PathBuf, heading: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.note.as_ref().map(|n| n.read(cx).path.clone());
        if here.as_ref() == Some(&path) {
            if let (Some(heading), Some(note)) = (heading, self.note.clone()) {
                self.go_to_heading(&note, &heading, cx);
            }
            return;
        }
        let trail = std::mem::take(&mut self.history);
        self.open_note(path, window, cx);
        self.history = trail;
        self.history.extend(here);
        if let (Some(heading), Some(note)) = (heading, self.note.clone()) {
            // The note lays out first.
            cx.on_next_frame(window, move |this, _, cx| this.go_to_heading(&note, &heading, cx));
        }
    }

    fn go_to_heading(&mut self, note: &Entity<Note>, anchor: &str, cx: &mut Context<Self>) {
        if !note.update(cx, |n, cx| n.go_to_heading(anchor, cx)) {
            self.show_toast(tf("status.heading_missing", &[("heading", &anchor)]), cx);
        }
    }

    /// The link editor for the link (picture, HTML) at the caret, or for a
    /// new link.
    pub fn edit_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.note.clone() else { return };
        let editor = note.read(cx).editor.clone();
        let object = editor.read(cx).object_at_caret();
        let sheet = cx.new(|cx| LinkSheet::new(object, editor, note.read(cx).dir(), window, cx));
        let sub = cx.subscribe_in(&sheet, window, |this, _, event: &crate::link::LinkEvent, window, cx| {
            this.sheet = None;
            match event {
                crate::link::LinkEvent::Open(url) => this.follow_link(url.to_string(), window, cx),
                crate::link::LinkEvent::Done => {
                    if let Some(note) = this.note.clone() {
                        Note::focus(&note, window, cx);
                    }
                }
            }
            cx.notify();
        });
        self._subscriptions.push(sub);
        self.sheet = Some(Sheet::Link(sheet));
        cx.notify();
    }

    pub fn pick_code_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.note.clone() else { return };
        let editor = note.read(cx).editor.clone();
        let current = editor.read(cx).code_block_at_caret().and_then(|b| b.lang);
        let picker = cx.new(|cx| washi_shared::code_lang::LangPicker::new(current.as_deref(), window, cx));
        let sub = cx.subscribe_in(&picker, window, move |this, _, event: &washi_shared::code_lang::LangEvent, window, cx| {
            this.sheet = None;
            if let washi_shared::code_lang::LangEvent::Pick(lang) = event {
                let lang = lang.clone();
                editor.update(cx, |e, cx| e.set_code_language(lang, cx));
            }
            if let Some(note) = this.note.clone() {
                Note::focus(&note, window, cx);
            }
            cx.notify();
        });
        self._subscriptions.push(sub);
        self.sheet = Some(Sheet::CodeLanguage(picker));
        cx.notify();
    }

    // ---- completion -------------------------------------------------------------

    /// `[[` lists notes, `:sm` lists emoji, while typing goes on.
    fn update_completion(&mut self, typed: bool, cx: &mut Context<Self>) {
        if !typed && self.completion.is_none() {
            return;
        }
        let Some(note) = self.note.clone() else { return };
        let editor = note.read(cx).editor.clone();
        let prefix = editor.read(cx).caret_prefix().map(str::to_string).filter(|_| !note.read(cx).is_source());
        let next = prefix.and_then(|prefix| {
            if washi_shared::complete::wiki_query(&prefix).is_some() && self.notes_cache.is_none() {
                self.notes_cache = Some(note_core::search::notes_in(&self.root, 20_000));
            }
            let notes = self.notes_cache.clone().unwrap_or_default();
            let emoji = Prefs::settings(cx).emoji_shortcodes;
            washi_shared::complete::complete(&prefix, &notes, Some(&self.root), emoji)
        });
        self.completion = match (next, self.completion.take()) {
            (Some(mut next), Some(old)) if old.kind == next.kind => {
                next.selected = old.selected.min(next.items.len().saturating_sub(1));
                Some(next)
            }
            (next, _) if typed => next,
            _ => None,
        };
        let open = self.completion.is_some();
        editor.update(cx, |e, _| e.set_completion_open(open));
        cx.notify();
    }

    fn completion_key(&mut self, key: markdown_editor::CompletionKey, window: &mut Window, cx: &mut Context<Self>) {
        use markdown_editor::CompletionKey;
        let Some(completion) = self.completion.as_mut() else { return };
        match key {
            CompletionKey::Up => completion.move_selection(-1),
            CompletionKey::Down => completion.move_selection(1),
            CompletionKey::Accept => {
                let index = completion.selected;
                self.accept_completion(index, window, cx);
            }
        }
        cx.notify();
    }

    /// Put completion `index` in place of the typed query.
    pub fn accept_completion(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(completion) = self.completion.take() else { return };
        let Some(item) = completion.items.get(index).cloned() else { return };
        let Some(note) = self.note.clone() else { return };
        let editor = note.read(cx).editor.clone();
        editor.update(cx, |state, cx| {
            state.set_completion_open(false);
            let Ok(mut range) = state.capture_suffix(completion.replace) else { return };
            // A `[[` typed with pairs on already has its `]]`.
            let closed = state
                .model()
                .caret()
                .and_then(|c| {
                    state.model().document().leaves().find(|l| l.id() == c.block).and_then(|l| l.text().map(|t| t[c.offset..].starts_with("]]")))
                })
                .unwrap_or(false);
            let wiki = completion.kind == washi_shared::complete::Kind::Wiki;
            let text = if wiki && !closed { format!("{}]]", item.insert) } else { item.insert.clone() };
            if state.replace_captured(&mut range, &text, cx).is_ok()
                && wiki
                && closed
                && let Some(caret) = state.model().caret()
            {
                let after = markdown_editor::BlockPosition::new(caret.block, caret.offset + 2);
                let _ = state.set_selection(markdown_editor::BlockSelection::caret(after), cx);
            }
        });
        Note::focus(&note, window, cx);
        cx.notify();
    }

    // ---- pages --------------------------------------------------------------------

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| SettingsView::new(window, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, event: &SettingsEvent, window, cx| match event {
            SettingsEvent::Close => {
                this.page = this.page_below();
                window.blur(cx);
                this.refresh(cx);
            }
            SettingsEvent::Changed => {
                settings::apply(window, cx);
                for note in this.open_notes() {
                    note.update(cx, |n, cx| n.apply_settings(cx));
                }
                this.refresh(cx);
            }
        });
        self._subscriptions.push(sub);
        self.page = Page::Settings(view);
        cx.notify();
    }

    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let root = self.root.clone();
        let view = cx.new(|cx| SearchView::new(root, window, cx));
        let sub = cx.subscribe_in(&view, window, |this, _, event: &SearchEvent, window, cx| match event {
            SearchEvent::Close => {
                this.page = this.page_below();
                window.blur(cx);
                cx.notify();
            }
            SearchEvent::Open { path, query } => {
                let query = query.clone();
                this.history.clear();
                this.open_note(path.clone(), window, cx);
                if let Some(note) = this.note.clone() {
                    cx.on_next_frame(window, move |this, window, cx| {
                        this.open_find(Some(query), window, cx);
                        let _ = note;
                    });
                }
            }
        });
        self._subscriptions.push(sub);
        self.page = Page::Search(view);
        cx.notify();
    }

    // ---- export -------------------------------------------------------------------

    /// Export the note and offer it to other apps (Files, Mail, Print…).
    pub fn export(&mut self, format: crate::export::Format, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        let Some(note) = self.note.clone() else { return };
        note.update(cx, |n, cx| n.save_now(cx));
        let job = crate::export::Job::new(&note, format, cx);
        self.show_toast(t("mobile.exporting"), cx);
        cx.spawn_in(window, async move |this, cx| {
            let result = cx.background_spawn(async move { job.run() }).await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(path) => {
                    this.toast = None;
                    cx.notify();
                    crate::ios::share_files(&[path]);
                }
                Err(e) => this.show_toast(tf("status.export_failed", &[("error", &e)]), cx),
            });
        })
        .detach();
    }

    // ---- render ---------------------------------------------------------------------

    fn render_list(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let at_root = self.dir == self.root;
        let title = if at_root {
            match Prefs::get(cx).mobile.storage {
                Storage::ICloud if crate::sync::icloud_dir(cx).is_some() => t("mobile.storage.icloud").to_string(),
                _ => t("mobile.notes").to_string(),
            }
        } else {
            self.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        };
        // On the iPhone Duo the buttons go to the status column when the
        // list is beside it (closed, or open on its side in Arabic and
        // Hebrew), or beside the status icons (open upright). Open on its
        // side the column otherwise serves the note, and the list keeps its
        // buttons, as on an iPad.
        let side = ui::bar_slots(window).side.is_some();
        let in_rail = side && (!ui::is_wide(window) || self.rail_by_sidebar(window));
        let top_slot = ui::top_slot(window);
        let mut trailing = Vec::new();
        if !in_rail {
            let (buttons, settings) = self.list_buttons(cx);
            trailing = buttons;
            trailing.push(settings);
            if top_slot.is_some() {
                trailing.push(div().px(px(4.)).child(self.new_note_button(36., cx)).into_any_element());
            }
        }
        let leading = if at_root {
            Vec::new()
        } else {
            vec![
                div()
                    .id("up")
                    .h(px(44.))
                    .pad_s(px(4.))
                    .pad_e(px(8.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .text_color(theme.primary)
                    .text_size(px(17.))
                    .child(ui::icon(ui::back_chevron(), 26., theme.primary))
                    .child(
                        self.dir
                            .parent()
                            .filter(|p| *p != self.root.as_path())
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| t("mobile.notes").to_string()),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.folder_up(cx)))
                    .into_any_element(),
            ]
        };
        let header = if let Some(slot) = top_slot {
            // One row beside the status icons: the title, smaller, and the buttons.
            ui::slot_header(window, slot).child(
                div()
                    .h(px(48.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .when(leading.is_empty(), |row| row.pad_s(px(16.)))
                    .children(leading)
                    .child(div().flex_1().min_w_0().align_start().text_size(px(22.)).font_weight(FontWeight::BOLD).truncate().child(title))
                    .children(trailing),
            )
        } else {
            let row = !leading.is_empty() || !trailing.is_empty();
            let top = ui::top_inset(window);
            div()
                .flex_none()
                .pt(top)
                .when(row, |d| {
                    d.child(div().h(px(48.)).px(px(4.)).flex().row_dir().items_center().children(leading).child(div().flex_1()).children(trailing))
                })
                // With the buttons in the rail, the title moves up, level
                // with the other screens' headers.
                .when(!row, |d| d.pt(top.max(insets.safe_area.top + px(16.))))
                .child(div().px(px(20.)).pb(px(8.)).align_start().text_size(px(34.)).font_weight(FontWeight::BOLD).truncate().child(title))
        };
        // New Note is in the rail or the top row then.
        let fab = !side && top_slot.is_none();
        let mut list = div()
            .id("entries")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .pb(insets.safe_area.bottom + if fab { px(96.) } else { px(16.) });
        if self.entries.is_empty() {
            list = list.child(
                div()
                    .pt(px(80.))
                    .px(px(40.))
                    .text_center()
                    .text_size(px(17.))
                    .text_color(theme.muted_foreground)
                    .child(t("mobile.empty_folder")),
            );
        }
        // Beside the open note (a tablet's split view), its row is marked.
        let open = ui::is_wide(window).then(|| self.note.as_ref().map(|note| note.read(cx).path.clone())).flatten();
        for (i, entry) in self.entries.iter().enumerate() {
            let current = open.as_ref() == Some(&entry.path);
            let path = entry.path.clone();
            let menu_path = entry.path.clone();
            let folder = entry.folder;
            let body = if folder {
                div()
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(12.))
                    .child(ui::icon("folder", 24., theme.primary))
                    .child(div().flex_1().min_w_0().align_start().text_size(px(17.)).truncate().child(entry.title.clone()))
                    .child(div().text_size(px(15.)).text_color(theme.muted_foreground).child(entry.count.to_string()))
                    .child(ui::icon(ui::forward_chevron(), 18., theme.muted_foreground))
            } else {
                div()
                    .flex()
                    .flex_col()
                    .align_start()
                    .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).truncate().child(entry.title.clone()))
                    .child(div().flex().row_dir().gap(px(8.)).text_size(px(15.)).text_color(theme.muted_foreground).child(
                        div().flex_1().min_w_0().line_clamp(2).text_ellipsis().child(if entry.preview.is_empty() { t("mobile.empty_note").to_string() } else { entry.preview.clone() }),
                    ))
            };
            list = list.child(
                div()
                    .id(("entry", i))
                    .mx(px(16.))
                    .pad_s(px(4.))
                    .py(px(10.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .border_b_1()
                    .border_color(theme.border)
                    .when(current, |row| row.mx(px(8.)).pad_s(px(12.)).rounded(px(10.)).bg(theme.muted).border_color(theme.muted))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if folder {
                            this.open_folder(path.clone(), cx);
                        } else {
                            this.history.clear();
                            this.open_note(path.clone(), window, cx);
                        }
                    }))
                    .child(div().flex_1().min_w_0().child(body))
                    .child(
                        ui::icon_button(("entry-menu", i), "ellipsis", theme.muted_foreground).on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.sheet = Some(Sheet::EntryMenu(menu_path.clone()));
                            cx.notify();
                        })),
                    ),
            );
        }
        let new_button = fab.then(|| self.new_note_button(60., cx).absolute().inset_e(px(20.)).bottom(insets.safe_area.bottom + px(16.)).shadow_lg());
        div().size_full().relative().flex().flex_col().child(header).child(list).children(new_button).into_any_element()
    }

    /// The list's buttons (sync with a Git folder, search, new folder), and
    /// settings apart: last in a header, at the foot of the rail.
    fn list_buttons(&mut self, cx: &mut Context<Self>) -> (Vec<AnyElement>, AnyElement) {
        let theme = cx.theme().clone();
        let mut buttons = vec![
            ui::icon_button("search", "search", theme.primary)
                .on_click(cx.listener(|this, _, window, cx| this.open_search(window, cx)))
                .into_any_element(),
            ui::icon_button("new-folder", "folder-plus", theme.primary)
                .on_click(cx.listener(|this, _, window, cx| this.ask_name(None, window, cx)))
                .into_any_element(),
        ];
        if Self::syncs_with_git(cx) {
            let busy = crate::sync::SyncState::busy(cx);
            buttons.insert(
                0,
                ui::icon_button("sync", if busy { "loader" } else { "refresh-cw" }, if busy { theme.muted_foreground } else { theme.primary })
                    .on_click(cx.listener(|_, _, _, cx| crate::sync::sync_now(cx)))
                    .into_any_element(),
            );
        }
        let settings = ui::icon_button("settings", "settings", theme.primary)
            .on_click(cx.listener(|this, _, window, cx| this.open_settings(window, cx)))
            .into_any_element();
        (buttons, settings)
    }

    /// Whether the notes are a Git clone there is a Sync button for.
    pub(crate) fn syncs_with_git(cx: &App) -> bool {
        Prefs::get(cx).mobile.storage == Storage::Git && Prefs::get(cx).git_dir().is_some_and(|d| d.is_dir())
    }

    /// The list's buttons for the rail, as many as `room` holds; when some
    /// don't fit, the last place goes to "…", a sheet with all of them.
    fn list_rail_tools(&mut self, room: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (mut buttons, settings) = self.list_buttons(cx);
        buttons.push(settings);
        if buttons.len() <= room {
            return buttons;
        }
        buttons.truncate(room.saturating_sub(1));
        if room > 0 {
            let theme = cx.theme().clone();
            buttons.push(
                ui::icon_button("list-menu", "ellipsis", theme.primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sheet = Some(Sheet::ListMenu);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        buttons
    }

    /// The round New Note button.
    fn new_note_button(&mut self, size: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = cx.theme().clone();
        div()
            .id("new-note")
            .flex_none()
            .size(px(size))
            .rounded_full()
            .bg(theme.primary)
            .flex()
            .items_center()
            .justify_center()
            .child(ui::icon("square-pen", (size * 0.44).round(), theme.primary_foreground))
            .on_click(cx.listener(|this, _, window, cx| this.new_note(window, cx)))
    }

    /// Whether the sidebar (the list or search) of a wide screen is the
    /// pane beside the Duo's status column: in Arabic and Hebrew it is on the
    /// start side, the right, where the column is.
    pub(crate) fn rail_by_sidebar(&self, window: &Window) -> bool {
        let Some(slot) = ui::bar_slots(window).side else {
            return false;
        };
        let on_right = slot.center().x > window.viewport_size().width / 2.;
        ui::is_wide(window) && self.shows_sidebar() && on_right == ui::rtl()
    }

    /// Whether a wide screen shows the list (or search) beside the note.
    /// Split view puts something else there.
    fn shows_sidebar(&self) -> bool {
        matches!(self.page, Page::Search(_)) || self.note.is_none() || (self.sidebar && self.beside.is_none())
    }

    /// The iPhone Duo's status column, under the status icons and clear of
    /// what the system shows there (`slot`). It holds the tools of the
    /// screen beside it (the list's when the list fills the screen or sits
    /// beside the column, else the open note's), and New Note at the foot
    /// of what the keyboard leaves of it. Tools that don't fit go to a
    /// menu; New Note stays the longest.
    fn render_rail(&mut self, slot: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let wide = ui::is_wide(window);
        // While typing, the bar over the keyboard runs on under the rail, its
        // "hide keyboard" where New Note would be: New Note steps aside.
        let keyboard = window.insets().ime.bottom;
        let typing = keyboard > px(0.);
        // Buttons are 44 points with 4 between, New Note 40 under them;
        // while typing, only above the bars over the keyboard.
        let bottom = if typing {
            let chips = if self.chips.any() { crate::bar::CHIPS_HEIGHT } else { px(0.) };
            slot.bottom().min(window.viewport_size().height - keyboard - crate::note::BAR_HEIGHT - chips)
        } else {
            slot.bottom()
        };
        let height = (bottom - slot.top()).max(px(0.)) + px(4.) - if typing { px(0.) } else { px(44.) };
        let room = (f32::from(height) / 48.).floor().max(0.) as usize;
        let tools = if self.rail_by_sidebar(window) {
            // Search beside the column has its own Cancel.
            if matches!(self.page, Page::Search(_)) { Vec::new() } else { self.list_rail_tools(room, cx) }
        } else if self.note.is_some() && (wide || matches!(self.page, Page::Note)) {
            self.note_tools(if typing { room.min(2) } else { room }, cx)
        } else if wide {
            // No note open: the list beside the placeholder has its own buttons.
            Vec::new()
        } else {
            self.list_rail_tools(room, cx)
        };
        div()
            .id("rail")
            .absolute()
            .left(slot.left())
            .top(slot.top())
            .w(slot.size.width)
            .when(!typing, |d| d.h(slot.size.height))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .children(tools)
            .when(!typing, |d| d.child(div().flex_1()).child(self.new_note_button(40., cx)))
            .into_any_element()
    }

    fn render_note(&mut self, note: Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let (title, source) = {
            let n = note.read(cx);
            (n.title(), n.is_source())
        };
        let back_label = self
            .history
            .last()
            .and_then(|p| p.file_stem())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                if self.dir == self.root {
                    t("mobile.notes").to_string()
                } else {
                    self.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                }
            });
        let back = div()
            .id("back")
            .h(px(44.))
            .max_w(px(130.))
            .pad_s(px(4.))
            .pad_e(px(8.))
            .flex()
            .row_dir()
            .items_center()
            .text_color(theme.primary)
            .text_size(px(17.))
            .child(ui::icon(ui::back_chevron(), 26., theme.primary))
            .child(div().truncate().child(back_label))
            .on_click(cx.listener(|this, _, window, cx| this.close_note(window, cx)))
            .into_any_element();
        // On the iPhone Duo the note's tools are in the rail (closed, or
        // open on its side with the note beside the rail) or the row beside
        // the status icons (open upright): no toolbar at the bottom, and its
        // word count goes under the title. With the list between the note
        // and the rail, the note has its tools as on an iPad.
        let rail = ui::bar_slots(window).side.is_some() && !self.rail_by_sidebar(window);
        let top_slot = ui::top_slot(window);
        let duo = rail || top_slot.is_some();
        let stats = duo.then(|| crate::bar::note_stats(&note, cx));
        let path = note.read(cx).path.clone();
        let title_el = div()
            .id("note-title")
            .min_w_0()
            .flex()
            .flex_col()
            // Centered in a bar; on the reading side in the top row.
            .when(top_slot.is_none(), |d| d.items_center())
            .child(div().max_w_full().when(top_slot.is_some(), |d| d.w_full().align_start()).truncate().child(title))
            .children(stats.map(|stats| {
                div()
                    .max_w_full()
                    .when(top_slot.is_some(), |d| d.w_full().align_start())
                    .truncate()
                    .text_size(px(12.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(theme.muted_foreground)
                    .child(stats)
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.ask_name(Some(path.clone()), window, cx)));
        let trailing = if rail || top_slot.is_some() {
            Vec::new()
        } else {
            vec![
                ui::icon_button("find", "text-search", theme.primary)
                    .on_click(cx.listener(|this, _, window, cx| this.open_find(None, window, cx)))
                    .into_any_element(),
                ui::icon_button("note-menu", "ellipsis", theme.primary)
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.blur(cx);
                        this.sheet = Some(Sheet::NoteMenu);
                        cx.notify();
                    }))
                    .into_any_element(),
            ]
        };
        // A tablet shows the list beside the note: no Back to it, but a
        // button that hides it for writing (Back stays for followed links).
        let mut leading = Vec::new();
        let split = self.split_shown(window);
        if ui::is_wide(window) {
            // The list sits on the start edge: on the right in Arabic and
            // Hebrew. Split view has the other pane there instead.
            let icon = match (self.sidebar, ui::rtl()) {
                (true, false) => "panel-left-close",
                (false, false) => "panel-left-open",
                (true, true) => "panel-right-close",
                (false, true) => "panel-right-open",
            };
            if !split {
                leading.push(
                    ui::icon_button("sidebar", icon, theme.primary)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sidebar = !this.sidebar;
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
            if !self.history.is_empty() {
                leading.push(back);
            }
        } else {
            leading.push(back);
        }
        let bar = if let Some(slot) = top_slot {
            // One row beside the status icons: Back, the title, the tools, New
            // Note (not while typing, as in the rail).
            let mut tools = self.note_tools(usize::MAX, cx);
            if window.insets().ime.bottom == px(0.) {
                tools.push(div().px(px(4.)).child(self.new_note_button(36., cx)).into_any_element());
            }
            ui::slot_header(window, slot).bg(theme.background).border_b_1().border_color(theme.border).child(
                div()
                    .h(px(48.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .children(leading)
                    .child(title_el.flex_1().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD))
                    .children(tools),
            )
        } else {
            ui::nav_bar(window, title_el, leading, trailing, &theme)
        };
        let focused = note.read(cx).has_focus(window, cx);
        let mut page = div().size_full().relative().flex().flex_col().child(bar);
        // Two notes side by side: a line under the title marks the one written in.
        if split && matches!(self.beside, Some(Beside::Note { .. })) {
            page = page.child(div().flex_none().h(px(2.)).bg(theme.primary));
        }
        if let Some(find) = self.find.as_ref() {
            page = page.child(self.render_find(find, cx));
        }
        page = page.child(note.clone());
        if source {
            page = page.child(self.render_source_badge(cx));
        }
        // Over the keyboard while typing; a toolbar at the bottom otherwise
        // (none on the iPhone Duo, whose tools are elsewhere).
        let bottom = if focused && !source {
            Some(self.render_format_bar(&note, window, cx))
        } else if focused {
            let by_rail = self.note_by_rail(window);
            Some(self.render_keyboard_bar(by_rail, window, cx))
        } else if duo {
            None
        } else {
            Some(self.render_note_toolbar(&note, window, cx))
        };
        page.children(bottom).into_any_element()
    }

    /// A tablet's screen: the note list (or search) on the left, the open
    /// note on the right.
    fn render_split(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        if self.split_shown(window)
            && let Some(note) = self.note.clone()
        {
            return self.render_beside(note, window, cx);
        }
        let side = match &self.page {
            Page::Search(view) => view.clone().into_any_element(),
            _ => self.render_list(window, cx),
        };
        let main = match self.note.clone() {
            Some(note) => self.render_note(note, window, cx),
            None => self.render_no_note(window, cx),
        };
        let show_side = self.shows_sidebar();
        // On a foldable, if asked, the list fills the screen up to the fold
        // and the note begins past it; the line runs down the crease.
        let fold = Prefs::get(cx).mobile.list_at_fold.then(|| ui::fold_split(window)).flatten();
        div()
            .size_full()
            .flex()
            .row_dir()
            .when(show_side, |d| {
                let sidebar = div().id("sidebar").flex_none().h_full().child(side);
                match fold {
                    Some((width, gap)) => d
                        .child(sidebar.w(width))
                        .child(div().flex_none().w(gap).h_full().flex().justify_center().child(div().w(px(1.)).h_full().bg(theme.border))),
                    None => d.child(sidebar.w(ui::SIDEBAR_WIDTH).border_e1().border_color(theme.border)),
                }
            })
            .child(div().flex_1().min_w_0().h_full().child(main))
            .into_any_element()
    }

    /// Split view: the note being written in and what is beside it, split
    /// at a foldable's fold, else down the middle. What is beside the note
    /// goes where the list would be, the start side; two notes stay where
    /// they were opened.
    fn render_beside(&mut self, note: Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let (other, active_first, preview) = match &self.beside {
            Some(Beside::Note { other, active_first }) => (Some(other.clone()), *active_first, None),
            Some(Beside::Preview(preview)) => (None, false, Some(preview.clone())),
            _ => (None, false, None),
        };
        let source = matches!(self.beside, Some(Beside::Source));
        let main = self.render_note(note.clone(), window, cx);
        let (start, end) = if let Some(other) = other {
            let other = self.render_other_note(other, window, cx);
            if active_first { (main, other) } else { (other, main) }
        } else if let Some(preview) = preview {
            (self.render_preview(preview, window, cx), main)
        } else if source {
            (self.render_mirror(&note, window, cx), main)
        } else {
            (self.render_pick(window, cx), main)
        };
        let pane = |content: AnyElement| div().h_full().min_w_0().overflow_hidden().child(content);
        let row = div().size_full().flex().row_dir();
        match ui::fold_split(window) {
            Some((width, gap)) => row
                .child(pane(start).flex_none().w(width))
                .child(div().flex_none().w(gap).h_full().flex().justify_center().child(div().w(px(1.)).h_full().bg(theme.border)))
                .child(pane(end).flex_1()),
            None => {
                let share = self.split_share;
                row.relative()
                    .child(pane(start).flex_none().w(relative(share)).border_e1().border_color(theme.border))
                    .child(pane(end).flex_1())
                    .child(self.split_handle(share, cx))
            }
        }
        .into_any_element()
    }

    /// The line between the panes, to drag (a double tap halves the
    /// screen again): a grip on it, and a finger's width around it. The
    /// finger is followed here: taken from the panes, it makes no tap.
    fn split_handle(&self, share: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let this = cx.entity().downgrade();
        // The row's bounds, for the finger's place along it.
        let watch = canvas(
            |bounds, _, _| bounds,
            move |_, bounds, window, _| {
                window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    let Some(this) = this.upgrade() else { return };
                    if event.phase == TouchPhase::Started {
                        let line = if ui::rtl() {
                            bounds.right() - bounds.size.width * share
                        } else {
                            bounds.left() + bounds.size.width * share
                        };
                        if window.default_prevented()
                            || !bounds.contains(&event.start_position)
                            || (event.start_position.x - line).abs() > HANDLE_WIDTH / 2.
                        {
                            return;
                        }
                        this.update(cx, |this, _| this.split_drag = Some(this.split_share));
                    } else if this.read(cx).split_drag.is_none() {
                        return;
                    }
                    // The pane under the finger doesn't scroll or select.
                    window.prevent_default();
                    cx.stop_propagation();
                    this.update(cx, |this, cx| this.drag_split(event, bounds, cx));
                });
            },
        )
        .absolute()
        .inset_0();
        let grip = div()
            .absolute()
            .top_0()
            .bottom_0()
            .inset_s(relative(share))
            .margin_s(-HANDLE_WIDTH / 4.)
            .w(HANDLE_WIDTH / 2.)
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(5.))
                    .h(px(40.))
                    .rounded_full()
                    .bg(if self.split_drag.is_some() { theme.primary } else { theme.muted_foreground.opacity(0.45) }),
            );
        div().absolute().inset_0().child(watch).child(grip)
    }

    /// The × that closes what is beside the note.
    fn close_beside_button(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        ui::icon_button("close-beside", "x", theme.primary)
            .on_click(cx.listener(|this, _, window, cx| this.close_beside(window, cx)))
            .into_any_element()
    }

    /// The note beside the one written in: a tap on it writes there.
    fn render_other_note(&mut self, other: Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let title = div()
            .id("other-title")
            .text_color(theme.muted_foreground)
            .child(other.read(cx).title())
            .on_click(cx.listener(|this, _, window, cx| this.activate_other(window, cx)));
        let close = self.close_beside_button(cx);
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(ui::nav_bar(window, title, vec![close], Vec::new(), &theme))
            .child(div().flex_none().h(px(2.)))
            .child(
                div()
                    .id("other-note")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    // The tap goes on to the editor too: the caret lands there.
                    .capture_any_mouse_down(cx.listener(|this, _, window, cx| this.activate_other(window, cx)))
                    .child(other),
            )
            .into_any_element()
    }

    /// The note's Markdown beside its page, both editable.
    fn render_mirror(&mut self, note: &Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(mirror) = note.read(cx).mirror.clone() else {
            return div().into_any_element();
        };
        let focused = mirror.read(cx).focus_handle(cx).is_focused(window);
        let insets = window.insets();
        let size = px(Prefs::settings(cx).font_size) * 0.9;
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom) + if focused { px(52.) } else { px(8.) };
        let close = self.close_beside_button(cx);
        let by_rail = ui::bar_slots(window).side.is_some_and(|slot| (slot.center().x > window.viewport_size().width / 2.) == ui::rtl());
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(ui::nav_bar(window, "Markdown", vec![close], Vec::new(), &theme))
            .child(
                div()
                    .id("mirror")
                    .flex_1()
                    .min_h_0()
                    .px(px(12.))
                    .pt(px(8.))
                    .pb(bottom)
                    .child(Editor::new(&mirror).h_full().bordered(false).text_size(size)),
            )
            .when(focused, |d| d.child(self.render_keyboard_bar(by_rail, window, cx)))
            .into_any_element()
    }

    /// The pages of the note's PDF export, and Export.
    fn render_preview(&mut self, preview: Entity<Preview>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let close = self.close_beside_button(cx);
        let export = ui::icon_button("export-preview", "share", theme.primary)
            .on_click(cx.listener(|this, _, window, cx| this.export(crate::export::Format::Pdf, window, cx)))
            .into_any_element();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(ui::nav_bar(window, t("mobile.beside_preview"), vec![close], vec![export], &theme))
            .child(preview)
            .into_any_element()
    }

    /// The list beside the note, to pick the note to open there.
    fn render_pick(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let current = self.note.as_ref().map(|n| n.read(cx).path.clone());
        let mut list = div()
            .id("pick")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pb(insets.safe_area.bottom + px(16.));
        let row = |id: ElementId| {
            div()
                .id(id)
                .mx(px(16.))
                .pad_s(px(4.))
                .py(px(12.))
                .flex()
                .row_dir()
                .items_center()
                .gap(px(12.))
                .border_b_1()
                .border_color(theme.border)
                .text_size(px(17.))
        };
        if self.dir != self.root {
            let parent = self
                .dir
                .parent()
                .filter(|p| *p != self.root.as_path())
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| t("mobile.notes").to_string());
            list = list.child(
                row("pick-up".into())
                    .text_color(theme.primary)
                    .child(ui::icon(ui::back_chevron(), 22., theme.primary))
                    .child(div().flex_1().min_w_0().align_start().truncate().child(parent))
                    .on_click(cx.listener(|this, _, _, cx| this.folder_up(cx))),
            );
        }
        for (i, entry) in self.entries.iter().enumerate() {
            let path = entry.path.clone();
            let folder = entry.folder;
            let here = current.as_ref() == Some(&entry.path);
            list = list.child(
                row(("pick", i).into())
                    .child(ui::icon(if folder { "folder" } else { "file-text" }, 22., if folder { theme.primary } else { theme.muted_foreground }))
                    .child(div().flex_1().min_w_0().align_start().truncate().child(entry.title.clone()))
                    .when(folder, |d| d.child(ui::icon(ui::forward_chevron(), 18., theme.muted_foreground)))
                    // The note written in can't open beside itself.
                    .when(here, |d| d.text_color(theme.muted_foreground))
                    .when(!here, |d| {
                        d.on_click(cx.listener(move |this, _, window, cx| {
                            if folder {
                                this.open_folder(path.clone(), cx);
                            } else {
                                this.open_beside_note(path.clone(), window, cx);
                            }
                        }))
                    }),
            );
        }
        let close = self.close_beside_button(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(ui::nav_bar(window, t("mobile.beside_title"), vec![close], Vec::new(), &theme))
            .child(list)
            .into_any_element()
    }

    /// The right side of a tablet with no note open.
    fn render_no_note(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(20.))
            .child(ui::icon("notebook-pen", 64., theme.muted_foreground))
            .child(
                ui::text_button("empty-new-note", t("mobile.new_note"), &theme)
                    .on_click(cx.listener(|this, _, window, cx| this.new_note(window, cx))),
            )
            .into_any_element()
    }

    fn render_source_badge(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        div()
            .id("source-badge")
            .absolute()
            .top(px(110.))
            .inset_e(px(12.))
            .child(ui::chip("leave-source", t("mobile.rich"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                if let Some(note) = this.note.clone() {
                    note.update(cx, |n, cx| n.toggle_source(window, cx));
                }
            })))
            .into_any_element()
    }

    fn render_toast(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        let message = self.toast.clone()?;
        let theme = cx.theme();
        let bottom = window.insets().ime.bottom.max(window.insets().safe_area.bottom) + px(70.);
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(bottom)
                .flex()
                .justify_center()
                .child(
                    div()
                        .max_w(px(340.))
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(12.))
                        .bg(theme.foreground.opacity(0.88))
                        .text_color(theme.background)
                        .text_size(px(15.))
                        .child(message),
                )
                .into_any_element(),
        )
    }
}

impl Render for Washi {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(target_os = "android")]
        gpui_android::set_back_enabled(self.can_go_back());
        ui::note_device(window, cx);
        let theme = cx.theme().clone();
        let body = match &self.page {
            Page::List | Page::Note | Page::Search(_) if ui::is_wide(window) => self.render_split(window, cx),
            Page::List => self.render_list(window, cx),
            Page::Note => match self.note.clone() {
                Some(note) => self.render_note(note, window, cx),
                None => self.render_list(window, cx),
            },
            Page::Settings(view) => view.clone().into_any_element(),
            Page::Search(view) => view.clone().into_any_element(),
        };
        // The Duo's rail stays beside the list and the note; settings and a
        // phone's search are pages of their own.
        let rail = ui::bar_slots(window)
            .rail
            .filter(|_| match &self.page {
                Page::List | Page::Note => true,
                Page::Search(_) => ui::is_wide(window),
                Page::Settings(_) => false,
            })
            .map(|slot| self.render_rail(slot, window, cx));
        let sheet = self.render_sheet(window, cx);
        let toast = self.render_toast(window, cx);
        // Side insets are physical (a cutout stays on its side in RTL too);
        // screens handle top and bottom themselves.
        let insets = window.insets();
        div()
            .size_full()
            .relative()
            .pl(insets.safe_area.left)
            .pr(insets.safe_area.right)
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            // Labels line up on the reading side; the note sets its own.
            .align_start()
            .child(body)
            .children(rail)
            .children(sheet)
            .children(toast)
            .when(matches!(self.page, Page::Note) && self.sheet.is_none(), |d| d.children(self.render_completion(window, cx)))
    }
}

/// `path` relative to the storage root, for display.
pub fn shown_path(path: &Path, root: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().into_owned()
}
