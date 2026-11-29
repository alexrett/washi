//! note-writer: a native WYSIWYG Markdown editor.

// GPUI macros expand to `gpui::...` paths; resolve them through the Kit.
extern crate gpui_kit as gpui;

mod appearance;
mod document;
mod filetree;
mod images;
mod keys;
mod pasteboard;
mod settings_window;
mod watch;
mod workspace;

use std::path::PathBuf;

use gpui_kit::*;
use note_core::session::SessionStore;

use crate::actions::*;
use crate::workspace::Workspace;

/// Bundle id; also names the folder in Application Support.
pub(crate) const APP_ID: &str = "app.notewriter";

/// Where settings, keymap, themes, the session and loose assets live.
static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The app's data folder (`~/Library/Application Support/app.notewriter`).
pub(crate) fn data_dir() -> PathBuf {
    DATA_DIR.get().cloned().unwrap_or_else(std::env::temp_dir)
}

pub(crate) mod actions {
    gpui_kit::actions!(
        note_writer,
        [
            Quit,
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
            ExportPdf
        ]
    );
}

fn main() {
    let open_paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let session_dir = std::env::var_os("NOTE_WRITER_SESSION_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| SessionStore::default_dir(APP_ID));
    let store = SessionStore::open(&session_dir).unwrap_or_else(|e| {
        eprintln!("note-writer: cannot open session dir {}: {e}", session_dir.display());
        std::process::exit(1);
    });
    let loaded = store.load();

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            markdown_editor::init(cx);
            cx.bind_keys(keys::default_bindings());
            // With no window to ask, quit right away.
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_action(|_: &OpenSettings, cx| settings_window::SettingsWindow::open(cx));
            let data_dir = session_dir.parent().map(PathBuf::from).unwrap_or_else(|| session_dir.clone());
            let _ = DATA_DIR.set(data_dir.clone());
            appearance::AppSettings::init(data_dir.join("settings.json"), data_dir.join("themes"), cx);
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
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Workspace::restore(store, loaded, open_paths, window, cx))
            })
            .expect("failed to open window");
            cx.activate(true);
        });
}
