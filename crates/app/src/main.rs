//! note-writer: a native WYSIWYG Markdown editor.

// GPUI macros expand to `gpui::...` paths; resolve them through the Kit.
extern crate gpui_kit as gpui;

mod appearance;
mod document;
mod filetree;
mod images;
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
            OpenSettings
        ]
    );
}

fn menus() -> Vec<Menu> {
    vec![
        Menu::new("Note Writer").items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Quit Note Writer", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("New Tab", NewFile),
            MenuItem::action("Open…", Open),
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::separator(),
            MenuItem::action("Save", Save),
            MenuItem::action("Save As…", SaveAs),
            MenuItem::separator(),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        // Edit menu (undo/redo/cut/copy/paste) comes in M5: the editor's
        // actions are private to its crate, so we need our own forwarding ones.
        Menu::new("View").items([
            MenuItem::action("Source Mode", ToggleSource),
            MenuItem::action("Typewriter Mode", ToggleTypewriter),
            MenuItem::separator(),
            MenuItem::action("Toggle Sidebar", ToggleSidebar),
            MenuItem::action("Files", ShowFiles),
            MenuItem::action("Outline", ShowOutline),
            MenuItem::separator(),
            MenuItem::action("Zoom In", ZoomIn),
            MenuItem::action("Zoom Out", ZoomOut),
            MenuItem::action("Actual Size", ZoomReset),
            MenuItem::separator(),
            MenuItem::action("Toggle Dark Theme", ToggleTheme),
        ]),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PrevTab),
        ]),
    ]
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
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-n", NewFile, None),
                KeyBinding::new("cmd-t", NewFile, None),
                KeyBinding::new("cmd-o", Open, None),
                KeyBinding::new("cmd-shift-o", OpenFolder, None),
                KeyBinding::new("cmd-s", Save, None),
                KeyBinding::new("cmd-shift-s", SaveAs, None),
                KeyBinding::new("cmd-w", CloseTab, None),
                KeyBinding::new("cmd-shift-]", NextTab, None),
                KeyBinding::new("cmd-shift-[", PrevTab, None),
                KeyBinding::new("ctrl-tab", NextTab, None),
                KeyBinding::new("ctrl-shift-tab", PrevTab, None),
                KeyBinding::new("cmd-\\", ToggleSidebar, None),
                KeyBinding::new("cmd-shift-1", ShowFiles, None),
                KeyBinding::new("cmd-shift-2", ShowOutline, None),
                KeyBinding::new("cmd-=", ZoomIn, None),
                KeyBinding::new("cmd-+", ZoomIn, None),
                KeyBinding::new("cmd--", ZoomOut, None),
                KeyBinding::new("cmd-0", ZoomReset, None),
                KeyBinding::new("cmd-shift-l", ToggleTheme, None),
                KeyBinding::new("cmd-/", ToggleSource, None),
                KeyBinding::new("f9", ToggleTypewriter, None),
                KeyBinding::new("cmd-,", OpenSettings, None),
            ]);
            // With no window to ask, quit right away.
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_action(|_: &OpenSettings, cx| settings_window::SettingsWindow::open(cx));
            let data_dir = session_dir.parent().map(PathBuf::from).unwrap_or_else(|| session_dir.clone());
            appearance::AppSettings::init(data_dir.join("settings.json"), data_dir.join("themes"), cx);
            cx.set_menus(menus());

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
