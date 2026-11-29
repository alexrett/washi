//! note-writer: a native WYSIWYG Markdown editor.

// GPUI macros expand to `gpui::...` paths; resolve them through the Kit.
extern crate gpui_kit as gpui;

mod workspace;

use std::path::PathBuf;

use gpui_kit::*;

use crate::actions::*;
use crate::workspace::Workspace;

pub(crate) const SAMPLE: &str = include_str!("sample.md");

pub(crate) mod actions {
    gpui_kit::actions!(
        note_writer,
        [Quit, NewFile, Open, Save, SaveAs, ZoomIn, ZoomOut, ZoomReset, ToggleTheme]
    );
}

fn menus() -> Vec<Menu> {
    vec![
        Menu::new("Note Writer").items([
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Quit Note Writer", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("New", NewFile),
            MenuItem::action("Open…", Open),
            MenuItem::separator(),
            MenuItem::action("Save", Save),
            MenuItem::action("Save As…", SaveAs),
        ]),
        // Edit menu (undo/redo/cut/copy/paste) comes in M5: the editor's
        // actions are private to its crate, so we need our own forwarding ones.
        Menu::new("View").items([
            MenuItem::action("Zoom In", ZoomIn),
            MenuItem::action("Zoom Out", ZoomOut),
            MenuItem::action("Actual Size", ZoomReset),
            MenuItem::separator(),
            MenuItem::action("Toggle Dark Theme", ToggleTheme),
        ]),
    ]
}

fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            markdown_editor::init(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-n", NewFile, None),
                KeyBinding::new("cmd-o", Open, None),
                KeyBinding::new("cmd-s", Save, None),
                KeyBinding::new("cmd-shift-s", SaveAs, None),
                KeyBinding::new("cmd-=", ZoomIn, None),
                KeyBinding::new("cmd-+", ZoomIn, None),
                KeyBinding::new("cmd--", ZoomOut, None),
                KeyBinding::new("cmd-0", ZoomReset, None),
                KeyBinding::new("cmd-shift-l", ToggleTheme, None),
            ]);
            // With no window to ask (all closed), quit right away.
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.set_menus(menus());
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(960.), px(760.)), cx)),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Workspace::new(path, window, cx))
            })
            .expect("failed to open window");
            cx.activate(true);
        });
}
