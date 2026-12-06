//! The sheets over the screen: menus, choices, a name to type, a question.

use crate::ui::Mirror as _;
use std::path::Path;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use markdown_editor::{BlockKind, EditorCommand};

use crate::app::{Beside, BesideKind, Sheet, Washi};
use crate::export::Format;
use crate::note::Note;
use crate::ui::{self, ButtonKind};

impl Washi {
    pub(crate) fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let refocus = matches!(self.sheet, Some(Sheet::Headings | Sheet::Insert));
        self.sheet = None;
        if refocus && let Some(note) = self.note.clone() {
            Note::focus(&note, window, cx);
            // The menu put the keyboard away; typing goes on.
            window.request_virtual_keyboard();
        } else if !refocus {
            window.blur(cx);
        }
        cx.notify();
    }

    pub fn render_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = cx.theme().clone();
        let content: AnyElement = match self.sheet.as_ref()? {
            Sheet::NoteMenu => self.note_menu(ui::is_wide(window), cx),
            Sheet::ListMenu => {
                let mut list = div().flex().flex_col();
                if Washi::syncs_with_git(cx) {
                    list = list.child(ui::action_row("list-sync", "refresh-cw", t("git.sync"), false, &theme).on_click(cx.listener(|this, _, _, cx| {
                        this.sheet = None;
                        crate::sync::sync_now(cx);
                        cx.notify();
                    })));
                }
                list.child(ui::action_row("list-search", "search", t("sidebar.search"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                    this.sheet = None;
                    this.open_search(window, cx);
                })))
                .child(
                    ui::action_row("list-new-folder", "folder-plus", t("mobile.new_folder"), false, &theme)
                        .on_click(cx.listener(|this, _, window, cx| this.ask_name(None, window, cx))),
                )
                .child(ui::action_row("list-settings", "settings", t("mobile.settings"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                    this.sheet = None;
                    this.open_settings(window, cx);
                })))
                .into_any_element()
            }
            Sheet::EntryMenu(path) => {
                let path = path.clone();
                let folder = path.is_dir();
                let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let (rename, share, delete, move_it) = (path.clone(), path.clone(), path.clone(), path.clone());
                let mut list = div()
                    .flex()
                    .flex_col()
                    .child(ui::sheet_title(name))
                    .child(ui::action_row("entry-rename", "pencil", t("mobile.rename"), false, &theme).on_click(cx.listener(
                        move |this, _, window, cx| this.ask_name(Some(rename.clone()), window, cx),
                    )));
                if !folder {
                    list = list.child(ui::action_row("entry-share", "share", t("mobile.share"), false, &theme).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.sheet = None;
                            crate::ios::share_files(&[share.clone()]);
                            cx.notify();
                        },
                    )));
                }
                list.child(ui::action_row("entry-move", "folder-input", t("mobile.move"), false, &theme).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.sheet = Some(Sheet::Move(move_it.clone()));
                        cx.notify();
                    },
                )))
                .child(ui::action_row("entry-delete", "trash", t("mobile.delete"), true, &theme).on_click(cx.listener(move |this, _, _, cx| {
                    this.sheet = Some(Sheet::Delete(delete.clone()));
                    cx.notify();
                })))
                .into_any_element()
            }
            Sheet::Move(path) => {
                let path = path.clone();
                let here = path.parent().map(Path::to_path_buf);
                let mut list = div()
                    .id("move-list")
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .child(ui::sheet_title(t("mobile.move_to")));
                for (i, (folder, depth)) in crate::app::all_folders(&self.root).into_iter().enumerate() {
                    // Not into itself, and not where it already is.
                    if folder.starts_with(&path) {
                        continue;
                    }
                    let current = here.as_ref() == Some(&folder);
                    let name = if depth == 0 {
                        t("mobile.notes").to_string()
                    } else {
                        folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                    };
                    let (from, to) = (path.clone(), folder.clone());
                    list = list.child(
                        div()
                            .id(("move-to", i))
                            .h(px(48.))
                            .pad_s(px(20. + 20. * depth as f32))
                            .pad_e(px(20.))
                            .flex()
                            .row_dir()
                            .items_center()
                            .gap(px(12.))
                            .text_size(px(17.))
                            .when(current, |d| d.text_color(theme.muted_foreground))
                            .child(ui::icon(if depth == 0 { "folder-root" } else { "folder" }, 22., theme.muted_foreground))
                            .child(div().flex_1().min_w_0().truncate().child(name))
                            .children(ui::check(current, &theme))
                            .when(!current, |d| {
                                d.on_click(cx.listener(move |this, _, window, cx| this.move_entry(from.clone(), to.clone(), window, cx)))
                            }),
                    );
                }
                list.into_any_element()
            }
            Sheet::Delete(path) => {
                let path = path.clone();
                let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let question = if path.is_dir() {
                    let count = note_core::search::notes_in(&path, 9999).len();
                    tf("mobile.delete_folder_confirm", &[("name", &name), ("count", &count)])
                } else {
                    tf("mobile.delete_confirm", &[("name", &name)])
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().px(px(20.)).pb(px(8.)).text_size(px(17.)).child(question))
                    .child(
                        div().px(px(20.)).child(
                            ui::wide_button("delete-yes", t("mobile.delete"), ButtonKind::Danger, &theme)
                                .on_click(cx.listener(move |this, _, window, cx| this.delete(path.clone(), window, cx))),
                        ),
                    )
                    .child(
                        div().px(px(20.)).child(
                            ui::wide_button("delete-no", t("mobile.cancel"), ButtonKind::Plain, &theme)
                                .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                        ),
                    )
                    .into_any_element()
            }
            Sheet::Headings => {
                let mut list = div().flex().flex_col().child(ui::sheet_title(t("mobile.style")));
                let levels: [(u8, f32); 5] = [(0, 17.), (1, 26.), (2, 22.), (3, 19.), (4, 17.)];
                for (level, size) in levels {
                    let label = if level == 0 { t("menu.format.paragraph").to_string() } else { tf("menu.format.heading", &[("n", &level)]) };
                    list = list.child(
                        div()
                            .id(("style", level as usize))
                            .h(px(52.))
                            .px(px(20.))
                            .flex()
                            .items_center()
                            .text_size(px(size))
                            .when_heading(level)
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let kind = if level == 0 { BlockKind::Paragraph } else { BlockKind::Heading { level } };
                                this.format(EditorCommand::SetBlockKind(kind), cx);
                                this.close_sheet(window, cx);
                            })),
                    );
                }
                list.into_any_element()
            }
            Sheet::Insert => {
                let items: [(&str, &str, &'static str, EditorCommand); 4] = [
                    ("insert-table", "table", "menu.format.table", EditorCommand::InsertTable { rows: 3, cols: 3 }),
                    ("insert-code", "square-code", "menu.format.code_block", EditorCommand::SetCodeBlock { lang: None }),
                    (
                        "insert-math",
                        "sigma",
                        "menu.format.math_block",
                        EditorCommand::SetCodeBlock { lang: Some(markdown_editor::preview::MATH_LANG.into()) },
                    ),
                    ("insert-rule", "minus", "menu.format.horizontal_rule", EditorCommand::InsertBlock(BlockKind::HorizontalRule)),
                ];
                let mut list = div().flex().flex_col().child(ui::sheet_title(t("mobile.insert")));
                for (id, icon, label, command) in items {
                    list = list.child(ui::action_row(id, icon, t(label), false, &theme).on_click(cx.listener(move |this, _, window, cx| {
                        this.format(command.clone(), cx);
                        this.close_sheet(window, cx);
                    })));
                }
                list.child(ui::action_row("insert-link", "link", t("menu.format.link"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                    this.sheet = None;
                    this.edit_link(window, cx);
                })))
                .child(ui::action_row("insert-picture", "image-plus", t("mobile.paste_picture"), false, &theme).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.close_sheet(window, cx);
                        if crate::ios::pasteboard_picture().is_some() {
                            this.paste_picture_only(cx);
                        } else {
                            this.show_toast(t("mobile.no_picture"), cx);
                        }
                    },
                )))
                .into_any_element()
            }
            Sheet::Outline => {
                let headings = self.note.as_ref().map(|n| n.read(cx).headings(cx)).unwrap_or_default();
                let mut list = div().id("outline").flex().flex_col().overflow_y_scroll().child(ui::sheet_title(t("mobile.outline")));
                if headings.is_empty() {
                    list = list.child(div().px(px(20.)).py(px(12.)).text_color(theme.muted_foreground).child(t("mobile.no_headings")));
                }
                for (i, (leaf, level, text)) in headings.into_iter().enumerate() {
                    list = list.child(
                        div()
                            .id(("heading", i))
                            .min_h(px(44.))
                            .py(px(8.))
                            .pad_s(px(20. + 16. * (level.saturating_sub(1)) as f32))
                            .pad_e(px(20.))
                            .flex()
                            .row_dir()
                            .items_center()
                            .text_size(px(if level == 1 { 17. } else { 16. }))
                            .when(level == 1, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(text)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.sheet = None;
                                if let Some(note) = this.note.clone() {
                                    note.update(cx, |n, cx| n.go_to_leaf(leaf, 0, cx));
                                }
                                cx.notify();
                            })),
                    );
                }
                list.into_any_element()
            }
            Sheet::Link(sheet) => sheet.clone().into_any_element(),
            Sheet::CodeLanguage(picker) => div()
                .flex()
                .flex_col()
                .child(ui::sheet_title(t("code.choose_language")))
                .child(div().px(px(12.)).flex().justify_center().child(picker.clone()))
                .into_any_element(),
            Sheet::Name { input, rename } => {
                let title = match rename {
                    None => t("mobile.new_folder"),
                    Some(_) => t("mobile.rename"),
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(ui::sheet_title(title))
                    .child(div().px(px(20.)).child(Input::new(input).cleanable(true)))
                    .child(
                        div()
                            .px(px(20.))
                            .flex()
                            .row_dir()
                            .gap(px(10.))
                            .child(
                                ui::wide_button("name-cancel", t("mobile.cancel"), ButtonKind::Plain, &theme)
                                    .flex_1()
                                    .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                            )
                            .child(
                                ui::wide_button("name-ok", t("mobile.done"), ButtonKind::Primary, &theme)
                                    .flex_1()
                                    .on_click(cx.listener(|this, _, window, cx| this.apply_name(window, cx))),
                            ),
                    )
                    .into_any_element()
            }
        };
        let this = cx.entity().downgrade();
        Some(ui::sheet(
            window,
            content,
            move |window, cx| {
                let _ = this.update(cx, |this, cx| this.close_sheet(window, cx));
            },
            cx,
        ))
    }

    /// `wide`: there is room to open something beside the note.
    fn note_menu(&mut self, wide: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let Some(note) = self.note.clone() else { return div().into_any_element() };
        let (path, source) = {
            let n = note.read(cx);
            (n.path.clone(), n.is_source())
        };
        let stats = note.read(cx).stats(cx);
        let summary = format!(
            "{}  ·  {}  ·  {}",
            tf("stats.words", &[("count", &stats.words)]),
            tf("stats.chars", &[("count", &stats.chars)]),
            tf("stats.reading", &[("count", &stats.words.div_ceil(200).max(1))])
        );
        let rename = path.clone();
        let share = path.clone();
        let delete = path.clone();
        // With its Markdown beside it, the note stays a page.
        let mirrored = matches!(self.beside, Some(Beside::Source));
        let beside = |id: &'static str, icon: &'static str, label: &'static str, kind: BesideKind| {
            ui::action_row(id, icon, label, false, &theme).on_click(cx.listener(move |this, _, window, cx| this.open_beside(kind, window, cx)))
        };
        let beside_rows = wide.then(|| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(div().px(px(20.)).pt(px(14.)).pb(px(4.)).text_size(px(13.)).text_color(theme.muted_foreground).child(t("mobile.beside_title").to_uppercase()))
                .child(beside("menu-beside-note", "columns-2", t("mobile.beside_note"), BesideKind::Note))
                .child(beside("menu-beside-markdown", "file-code", "Markdown", BesideKind::Source))
                .child(beside("menu-beside-preview", "file-search", t("mobile.beside_preview"), BesideKind::Preview))
                .child(div().mt(px(6.)).mb(px(6.)).mx(px(20.)).h(px(1.)).bg(theme.border))
        });
        div()
            .id("note-menu")
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .child(div().px(px(20.)).pb(px(8.)).text_size(px(13.)).text_color(theme.muted_foreground).child(summary))
            .child(ui::action_row("menu-find", "search", t("mobile.find"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                this.sheet = None;
                this.open_find(None, window, cx);
            })))
            .child(ui::action_row("menu-outline", "list-tree", t("mobile.outline"), false, &theme).on_click(cx.listener(|this, _, _, cx| {
                this.sheet = Some(Sheet::Outline);
                cx.notify();
            })))
            .when(!mirrored, |d| {
                d.child(
                    ui::action_row("menu-source", "file-code", if source { t("mobile.rich") } else { t("mobile.source") }, false, &theme).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.sheet = None;
                            if let Some(note) = this.note.clone() {
                                note.update(cx, |n, cx| n.toggle_source(window, cx));
                            }
                            cx.notify();
                        }),
                    ),
                )
            })
            .children(beside_rows)
            .child(ui::action_row("menu-share", "share", t("mobile.share_markdown"), false, &theme).on_click(cx.listener(move |this, _, _, cx| {
                this.sheet = None;
                if let Some(note) = this.note.clone() {
                    note.update(cx, |n, cx| n.save_now(cx));
                }
                crate::ios::share_files(&[share.clone()]);
                cx.notify();
            })))
            .child(ui::action_row("menu-pdf", "file-down", t("mobile.export_pdf"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                this.export(Format::Pdf, window, cx)
            })))
            .child(ui::action_row("menu-docx", "file-text", t("mobile.export_docx"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                this.export(Format::Docx, window, cx)
            })))
            .child(ui::action_row("menu-html", "globe", t("mobile.export_html"), false, &theme).on_click(cx.listener(|this, _, window, cx| {
                this.export(Format::Html, window, cx)
            })))
            .child(ui::action_row("menu-rename", "pencil", t("mobile.rename"), false, &theme).on_click(cx.listener(move |this, _, window, cx| {
                this.ask_name(Some(rename.clone()), window, cx)
            })))
            .child(ui::action_row("menu-delete", "trash", t("mobile.delete"), true, &theme).on_click(cx.listener(move |this, _, _, cx| {
                this.sheet = Some(Sheet::Delete(delete.clone()));
                cx.notify();
            })))
            .into_any_element()
    }

    /// The pasteboard's picture into the note (Insert → Picture).
    pub(crate) fn paste_picture_only(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.note.clone() else { return };
        let Some((bytes, ext)) = crate::ios::pasteboard_picture() else { return };
        let Some(dir) = note.read(cx).dir() else { return };
        match washi_shared::markup::save_picture(&dir.join("assets"), &bytes, ext) {
            Ok(file) => {
                let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let markdown = washi_shared::markup::image_markdown(&format!("assets/{name}"), "", None);
                note.update(cx, |n, cx| n.insert_markdown(&markdown, cx));
            }
            Err(e) => self.show_toast(tf("status.failed", &[("error", &e)]), cx),
        }
    }
}

/// Headings in the style menu look like headings.
trait HeadingLook {
    fn when_heading(self, level: u8) -> Self;
}

impl HeadingLook for Stateful<Div> {
    fn when_heading(self, level: u8) -> Self {
        if level > 0 { self.font_weight(FontWeight::BOLD) } else { self }
    }
}
