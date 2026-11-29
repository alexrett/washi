//! The window's content: one document in the block editor, plus a status
//! line. Tabs and the sidebar arrive in M2.

use std::path::{Path, PathBuf};

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use markdown_editor::{BlockEditor, BlockEditorEvent, BlockEditorState};
use note_core::{fsio, preserve};

use crate::actions::*;

const BASE_REM: f32 = 16.;
const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 3.0;

/// What to do after the user answered "save changes?".
type Then = Box<dyn FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>)>;

pub struct Workspace {
    editor: Entity<BlockEditorState>,
    scroll: ScrollHandle,
    path: Option<PathBuf>,
    /// The file text as last read from or written to disk. Saves merge the
    /// editor's document into it so untouched blocks keep their spelling.
    base: String,
    /// Editor revision at the last open or save; differing means unsaved.
    saved_revision: u64,
    revision: u64,
    zoom: f32,
    status: SharedString,
}

impl Workspace {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scroll = ScrollHandle::new();
        let editor = cx.new(|cx| {
            let mut state = BlockEditorState::new(window, cx);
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

        let handle = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(this) = handle.upgrade() else { return true };
            if !this.read(cx).dirty() {
                return true;
            }
            this.update(cx, |this, cx| {
                this.confirm_discard(window, cx, Box::new(|_, window, _| window.remove_window()))
            });
            false
        });

        let mut this = Self {
            editor,
            scroll,
            path: None,
            base: String::new(),
            saved_revision: 0,
            revision: 0,
            zoom: 1.0,
            status: SharedString::default(),
        };
        match path {
            Some(path) => this.load(path, window, cx),
            None => this.load_text(None, crate::SAMPLE.to_string(), window, cx),
        }
        this
    }

    fn dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    fn update_title(&self, window: &mut Window) {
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
            Ok(text) => self.load_text(Some(path), text, window, cx),
            Err(err) => self.status = format!("Не открыть {}: {err}", path.display()).into(),
        }
        cx.notify();
    }

    /// Replace the document. `base` is what a save will merge into.
    fn load_text(
        &mut self,
        path: Option<PathBuf>,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let result = self.editor.update(cx, |state, cx| state.set_source(&text, cx));
        self.status = match result {
            Ok(()) => SharedString::default(),
            Err(err) => format!("Ошибка разбора: {err}").into(),
        };
        self.revision = self.editor.read(cx).revision();
        self.saved_revision = self.revision;
        self.base = if path.is_some() { text } else { String::new() };
        self.path = path;
        self.update_title(window);
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    /// Write the document to `path`. Returns whether it was written.
    fn write_to(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let edited = self.editor.read(cx).source();
        // Saving under a new name keeps the old spelling too: it is the same text.
        let text = preserve::merge(&self.base, &edited, &markdown_editor::canonicalize);
        let ok = match fsio::write_atomic(&path, text.as_bytes()) {
            Ok(()) => {
                self.base = text;
                self.path = Some(path);
                self.saved_revision = self.revision;
                self.status = "Сохранено".into();
                true
            }
            Err(err) => {
                self.status = format!("Не сохранить: {err}").into();
                false
            }
        };
        self.update_title(window);
        cx.notify();
        ok
    }

    /// Save to the current path, or ask for one. `then` runs after a
    /// successful save only.
    fn save_then(&mut self, window: &mut Window, cx: &mut Context<Self>, then: Option<Then>) {
        if let Some(path) = self.path.clone() {
            if self.write_to(path, window, cx)
                && let Some(then) = then
            {
                then(self, window, cx);
            }
            return;
        }
        self.save_as_then(window, cx, then);
    }

    fn save_as_then(&mut self, window: &mut Window, cx: &mut Context<Self>, then: Option<Then>) {
        let dir = self
            .path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_default();
        let name = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Без имени.md".into());
        let target = cx.prompt_for_new_path(&dir, Some(&name));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = target.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                if this.write_to(path, window, cx)
                    && let Some(then) = then
                {
                    then(this, window, cx);
                }
            });
        })
        .detach();
    }

    /// Run `then` now if there is nothing unsaved; otherwise ask whether to
    /// save, discard or cancel first.
    fn confirm_discard(&mut self, window: &mut Window, cx: &mut Context<Self>, then: Then) {
        if !self.dirty() {
            then(self, window, cx);
            return;
        }
        let name = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Без имени".into());
        let answer = window.prompt(
            PromptLevel::Warning,
            &format!("Сохранить изменения в «{name}»?"),
            Some("Если не сохранить, изменения пропадут."),
            &["Сохранить", "Не сохранять", "Отмена"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else { return };
            let _ = this.update_in(cx, |this, window, cx| match choice {
                0 => this.save_then(window, cx, Some(then)),
                1 => then(this, window, cx),
                _ => {}
            });
        })
        .detach();
    }

    fn new_file(&mut self, _: &NewFile, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_discard(
            window,
            cx,
            Box::new(|this, window, cx| this.load_text(None, String::new(), window, cx)),
        );
    }

    fn open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_discard(
            window,
            cx,
            Box::new(|_, window, cx| {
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
            }),
        );
    }

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        self.save_then(window, cx, None);
    }

    fn save_as(&mut self, _: &SaveAs, window: &mut Window, cx: &mut Context<Self>) {
        self.save_as_then(window, cx, None);
    }

    fn quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_discard(window, cx, Box::new(|_, _, cx| cx.quit()));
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
        self.update_title(window);
        let theme = cx.theme();
        let mut status = format!(
            "{}  ·  масштаб {:.0}%",
            if self.dirty() { "изменён" } else { "сохранён" },
            self.zoom * 100.
        );
        if !self.status.is_empty() {
            status.push_str("  ·  ");
            status.push_str(&self.status);
        }
        div()
            .key_context("Workspace")
            .on_action(cx.listener(Self::new_file))
            .on_action(cx.listener(Self::open))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::save_as))
            .on_action(cx.listener(Self::quit))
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
