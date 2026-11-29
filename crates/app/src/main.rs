//! M0 spike: one window with the block editor, a native menu bar,
//! open/save, whole-UI zoom and a light/dark switch. Its only job is to
//! show whether GPUI + gpui-kit-markdown-editor is good enough to build on.

// GPUI macros expand to `gpui::...` paths; resolve them through the Kit.
extern crate gpui_kit as gpui;

use std::path::{Path, PathBuf};

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use markdown_editor::{BlockEditor, BlockEditorEvent, BlockEditorState};

actions!(
    note_writer,
    [Quit, Open, Save, ZoomIn, ZoomOut, ZoomReset, ToggleTheme]
);

const SAMPLE: &str = include_str!("sample.md");
const BASE_REM: f32 = 16.;
const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 3.0;

struct Workspace {
    editor: Entity<BlockEditorState>,
    scroll: ScrollHandle,
    path: Option<PathBuf>,
    /// Revision of the last open or save; the document is dirty when it differs.
    saved_revision: u64,
    revision: u64,
    zoom: f32,
    status: SharedString,
}

impl Workspace {
    fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (source, status) = match &path {
            Some(p) => match std::fs::read_to_string(p) {
                Ok(text) => (text, SharedString::from("")),
                Err(err) => (String::new(), format!("Не открыть {}: {err}", p.display()).into()),
            },
            None => (SAMPLE.to_string(), SharedString::from("")),
        };
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut state = BlockEditorState::new(window, cx).with_source(&source);
            state.set_scroll_handle(scroll.clone());
            state
        });
        cx.subscribe(&editor, |this, _, event: &BlockEditorEvent, cx| {
            if let BlockEditorEvent::Changed { revision, .. } = event {
                this.revision = *revision;
                cx.notify();
            }
        })
        .detach();
        editor.update(cx, |state, cx| state.focus(window, cx));
        let this = Self {
            editor,
            scroll,
            path,
            saved_revision: 0,
            revision: 0,
            zoom: 1.0,
            status,
        };
        this.update_title(window, cx);
        this
    }

    fn dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    fn update_title(&self, window: &mut Window, _cx: &mut Context<Self>) {
        let name = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Без имени".into());
        window.set_window_title(&name);
        window.set_window_edited(self.dirty());
        window.set_document_path(self.path.as_deref());
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let result = self.editor.update(cx, |state, cx| state.set_source(&text, cx));
                self.status = match result {
                    Ok(()) => SharedString::from(""),
                    Err(err) => format!("Ошибка разбора: {err}").into(),
                };
                self.path = Some(path);
                self.saved_revision = self.revision;
            }
            Err(err) => self.status = format!("Не открыть {}: {err}", path.display()).into(),
        }
        self.update_title(window, cx);
        cx.notify();
    }

    fn write_to(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.editor.read(cx).source();
        match write_atomic(&path, source.as_bytes()) {
            Ok(()) => {
                self.path = Some(path);
                self.saved_revision = self.revision;
                self.status = "Сохранено".into();
            }
            Err(err) => self.status = format!("Не сохранить: {err}").into(),
        }
        self.update_title(window, cx);
        cx.notify();
    }

    fn open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Открыть".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else { return };
            let Some(path) = paths.pop() else { return };
            let _ = this.update_in(cx, |this, window, cx| this.load(path, window, cx));
        })
        .detach();
    }

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.path.clone() {
            self.write_to(path, window, cx);
            return;
        }
        let dir = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let target = cx.prompt_for_new_path(&dir, Some("Без имени.md"));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = target.await else { return };
            let _ = this.update_in(cx, |this, window, cx| this.write_to(path, window, cx));
        })
        .detach();
    }

    fn set_zoom(&mut self, zoom: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        window.set_rem_size(px(BASE_REM * self.zoom));
        window.refresh();
        cx.notify();
    }

    fn zoom_in(&mut self, _: &ZoomIn, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom * ZOOM_STEP, window, cx);
    }

    fn zoom_out(&mut self, _: &ZoomOut, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom / ZOOM_STEP, window, cx);
    }

    fn zoom_reset(&mut self, _: &ZoomReset, window: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(1.0, window, cx);
    }

    fn toggle_theme(&mut self, _: &ToggleTheme, window: &mut Window, cx: &mut Context<Self>) {
        let next = if cx.theme().mode.is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        Theme::change(next, Some(window), cx);
        window.refresh();
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_title(window, cx);
        let theme = cx.theme();
        let status = format!(
            "{}  ·  масштаб {:.0}%{}",
            if self.dirty() { "изменён" } else { "сохранён" },
            self.zoom * 100.,
            if self.status.is_empty() {
                String::new()
            } else {
                format!("  ·  {}", self.status)
            }
        );
        div()
            .key_context("Workspace")
            .on_action(cx.listener(Self::open))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::zoom_in))
            .on_action(cx.listener(Self::zoom_out))
            .on_action(cx.listener(Self::zoom_reset))
            .on_action(cx.listener(Self::toggle_theme))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .id("document")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div().flex().justify_center().min_h_full().child(
                            BlockEditor::new(&self.editor)
                                .w_full()
                                .max_w(rems(48.))
                                .min_h_full()
                                .px(rems(2.))
                                .py(rems(2.)),
                        ),
                    ),
            )
            .child(
                div()
                    .px(rems(0.75))
                    .py(rems(0.25))
                    .border_t_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(status),
            )
    }
}

/// Write via a temp file in the same directory, fsync, then rename, so a crash
/// never leaves a half-written file behind.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.tmp-{}", std::process::id()));
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

fn menus() -> Vec<Menu> {
    vec![
        Menu::new("Note Writer").items([
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("Quit Note Writer", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("Open…", Open),
            MenuItem::action("Save", Save),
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
                KeyBinding::new("cmd-o", Open, None),
                KeyBinding::new("cmd-s", Save, None),
                KeyBinding::new("cmd-=", ZoomIn, None),
                KeyBinding::new("cmd-+", ZoomIn, None),
                KeyBinding::new("cmd--", ZoomOut, None),
                KeyBinding::new("cmd-0", ZoomReset, None),
                KeyBinding::new("cmd-shift-l", ToggleTheme, None),
            ]);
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
