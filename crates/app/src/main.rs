//! Washi: a native WYSIWYG Markdown editor.

// No console window behind the app on Windows (debug builds keep it for logs).
#![cfg_attr(all(windows, not(debug_assertions), not(test)), windows_subsystem = "windows")]

// GPUI macros expand to `gpui::...` paths; resolve them through the Kit.
extern crate gpui_kit as gpui;

mod appearance;
mod assistant;
mod decorations;
mod default_app;
mod document;
mod filetree;
mod find;
mod folder_search;
mod git_panel;
mod inspector;
mod instance;
mod keys;
mod pandoc_setup;
mod pasteboard;
mod presenter;
mod print;
mod quick_open;
mod rem_scope;
mod settings_window;
mod share;
mod spelling;
mod tip;
mod watch;
mod workspace;

use std::path::PathBuf;

use gpui_kit::*;
use note_core::session::SessionStore;

use crate::actions::*;
use crate::workspace::Workspace;

/// Bundle id; also names the folder in Application Support.
pub(crate) const APP_ID: &str = "dev.malikov.washi";
/// Before the rename: its data folder is moved over on first launch.
const OLD_APP_ID: &str = "app.notewriter";
/// The name in the menu bar, the Dock and dialogs.
pub(crate) const APP_NAME: &str = "Washi";

/// Where settings, keymap, themes, the session and loose assets live.
static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The app's data folder (`~/Library/Application Support/dev.malikov.washi`).
pub(crate) fn data_dir() -> PathBuf {
    DATA_DIR.get().cloned().unwrap_or_else(std::env::temp_dir)
}

pub(crate) mod actions {
    gpui_kit::actions!(
        washi,
        [
            Quit,
            Hide,
            HideOthers,
            ShowAll,
            NewFile,
            Open,
            OpenFolder,
            Save,
            SaveAs,
            CloseTab,
            NextTab,
            PrevTab,
            ToggleSidebar,
            ShowFiles,
            ShowOutline,
            ZoomIn,
            ZoomOut,
            ZoomReset,
            ToggleTheme,
            ToggleSource,
            ToggleTypewriter,
            OpenSettings,
            // Edit: forwarded to the WYSIWYG or the source editor.
            Undo,
            Redo,
            Cut,
            Copy,
            Paste,
            PastePlain,
            SelectAll,
            // Format: editor commands without an editor action of their own.
            Heading1,
            Heading2,
            Heading3,
            Heading4,
            Heading5,
            Heading6,
            Quote,
            BulletList,
            NumberedList,
            TaskList,
            CodeBlock,
            MathBlock,
            InsertTable,
            HorizontalRule,
            Strikethrough,
            Highlight,
            ExportHtml,
            ExportDocx,
            ExportPdf,
            ExportSlides,
            Present,
            NewPresentation,
            CloseOtherTabs,
            OpenLink,
            CloseFolder,
            CloseTabsToRight,
            CloseTabsToLeft,
            CloseAllTabs,
            SlideTitle,
            SlideBullets,
            SlideColumns,
            SlidePictureLeft,
            SlidePictureRight,
            SlideSection,
            SlideNotes,
            Share,
            ToggleAssistant,
            // Find and replace in the document, search in the folder.
            Find,
            FindReplace,
            FindNext,
            FindPrevious,
            SearchFolder,
            QuickOpen,
            ClearRecent,
            Print,
            ToggleFocusMode,
            ExportEpub,
            ExportLatex,
            ExportOdt,
            ExportRtf
        ]
    );

    /// File → Open Recent: a file or a folder.
    #[derive(Clone, PartialEq, Eq, serde::Deserialize, gpui_kit::Action)]
    #[action(namespace = washi, no_json)]
    pub struct OpenRecent {
        pub path: String,
    }
}

/// The app was called Note Writer: take its settings, keymap, themes and
/// session (unsaved texts included) along, once.
/// The chevron of a row that opens or expands: it points to the end edge
/// (left in Arabic and Hebrew).
pub(crate) fn forward_chevron() -> gpui_kit::assets::IconName {
    if washi_shared::direction::rtl() { gpui_kit::assets::IconName::ChevronLeft } else { gpui_kit::assets::IconName::ChevronRight }
}

fn migrate_data_dir() {
    let Some(support) = dirs_data_dir() else { return };
    let (old, new) = (support.join(OLD_APP_ID), support.join(APP_ID));
    if old.is_dir() && !new.exists() {
        if let Err(e) = std::fs::rename(&old, &new) {
            eprintln!("washi: cannot move {} to {}: {e}", old.display(), new.display());
        }
    }
}

fn dirs_data_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
}

fn main() {
    let open_paths = instance::paths_from_args();
    migrate_data_dir();
    let session_dir = std::env::var_os("WASHI_SESSION_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| SessionStore::default_dir(APP_ID));
    let data_dir = session_dir.parent().map(PathBuf::from).unwrap_or_else(|| session_dir.clone());

    // A second launch hands its files to the running app.
    let listener = match instance::claim(&data_dir, &open_paths) {
        instance::Claim::HandedOver => return,
        instance::Claim::Primary(listener) => listener,
    };

    let store = SessionStore::open(&session_dir).unwrap_or_else(|e| {
        eprintln!("washi: cannot open session dir {}: {e}", session_dir.display());
        std::process::exit(1);
    });
    let loaded = store.load();

    // Files to open while running: from Finder / the Dock, and from later
    // launches. Finder's may arrive before the window exists; they wait.
    let (open_tx, mut open_rx) = futures::channel::mpsc::unbounded::<instance::Batch>();
    if let Some(listener) = listener {
        instance::listen(listener, open_tx.clone());
    }
    // Web images load through this; without it GPUI refuses every URL.
    let app = gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_http_client(washi_shared::http::Client::new());
    app.on_open_urls(move |urls| {
        let _ = open_tx.unbounded_send(instance::paths_from_urls(&urls));
    });
    app.run(move |cx| {
        gpui_kit::init(cx);
        markdown_editor::init(cx);
        cx.bind_keys(keys::default_bindings());
        // With no window to ask, quit right away.
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.on_action(|_: &OpenSettings, cx| settings_window::SettingsWindow::open(cx));
        appearance::init_zoom_actions(cx);
        assistant::init(cx);
        default_app::init(cx);
        let _ = DATA_DIR.set(data_dir.clone());
        appearance::AppSettings::init(data_dir.join("settings.json"), data_dir.join("themes"), cx);
        pandoc_setup::register();
        // Snapshot every default binding, apply keymap.json, build menus.
        keys::Keymap::init(data_dir.join("keymap.json"), cx);

        let window_bounds = match loaded.session.ui.window {
            Some(r) if r.width >= 300. && r.height >= 200. => WindowBounds::Windowed(Bounds::new(
                point(px(r.x), px(r.y)),
                size(px(r.width), px(r.height)),
            )),
            _ => WindowBounds::centered(None, size(px(1100.), px(780.)), cx),
        };
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            // No system title bar on macOS: the workspace draws its own top
            // bar with the traffic lights in it, and moves the window itself.
            // Linux and Windows keep the system's (with its window buttons)
            // until Washi draws its own there too.
            titlebar: Some(TitlebarOptions {
                title: (!cfg!(target_os = "macos")).then(|| APP_NAME.into()),
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: cfg!(target_os = "macos").then(|| point(px(14.), px(13.))),
            }),
            app_owns_titlebar_drag: cfg!(target_os = "macos"),
            window_min_size: Some(size(px(480.), px(320.))),
            // Wayland app_id / X11 WM_CLASS: ties the window to dev.malikov.washi.desktop.
            app_id: Some(APP_ID.into()),
            ..Default::default()
        };
        let (window, workspace) = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Workspace::restore(store, loaded, open_paths, window, cx))
        })
        .expect("failed to open window");
        cx.activate(true);

        cx.spawn(async move |cx| {
            use futures::StreamExt as _;
            while let Some(batch) = open_rx.next().await {
                let _ = cx.update_window(window, |_, window, cx| {
                    workspace.update(cx, |workspace, cx| workspace.open_paths(batch, window, cx));
                    window.activate_window();
                });
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
}
