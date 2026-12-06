//! What sits over the keyboard while a note is edited: the format bar, the
//! chips for where the caret is (a link, a misspelled word, a code block, a
//! table), the completion list; the find bar under the title; the toolbar
//! at the bottom when the keyboard is down.

use crate::ui::Mirror as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use markdown_editor::{BlockEditorState, BlockKind, BlockSelection, CaretObject, EditorCommand, MarkKind, MarkState, SearchStatus, TableEdit};

use crate::app::{Sheet, Washi};
use crate::note::Note;
use crate::{ios, ui};

/// What the caret is on, for the chips over the format bar.
#[derive(Default)]
pub struct ContextChips {
    pub link: Option<SharedString>,
    /// A picture or a piece of HTML at the caret.
    pub object: Option<&'static str>,
    /// In a code block: its language (empty: none).
    pub code: Option<String>,
    pub table: bool,
    /// A misspelled word under the caret: (leaf, range, word, guesses).
    pub spelling: Option<(markdown_editor::BlockId, std::ops::Range<usize>, String, Vec<String>)>,
    pub selection: bool,
    pub marks: Vec<MarkKind>,
    /// The indent buttons would do something here.
    pub indent: bool,
    pub outdent: bool,
}

impl ContextChips {
    /// `typing`: the caret is where typing left it, so its word is not
    /// offered for correction yet.
    pub fn read(note: &Entity<Note>, typing: bool, cx: &App) -> Self {
        let editor = note.read(cx).editor.read(cx);
        let selection = !matches!(editor.selection(), BlockSelection::Text { anchor, head } if anchor == head);
        let kind = editor.block_kind_at_caret();
        let object = match editor.object_at_caret() {
            Some(CaretObject::Image { .. }) => Some("mobile.picture"),
            Some(CaretObject::Atom { source, .. } | CaretObject::Block { source, .. }) => {
                Some(if washi_shared::markup::lone_img(&source).is_some() { "mobile.picture" } else { "mobile.html" })
            }
            _ => None,
        };
        let spelling = (!selection && !typing)
            .then(|| editor.caret_bounds())
            .flatten()
            .and_then(|caret| editor.misspelled_at(caret.center()))
            .map(|(block, range, word)| {
                let guesses = ios::guesses(&word);
                (block, range, word, guesses)
            });
        let marks = [MarkKind::Bold, MarkKind::Italic, MarkKind::Strikethrough, MarkKind::Code, MarkKind::Highlight]
            .into_iter()
            .filter(|kind| editor.model().mark_state(*kind) == MarkState::On)
            .collect();
        let code = editor.code_block_at_caret().map(|b| b.lang.unwrap_or_default());
        let table = matches!(kind, Some(BlockKind::TableCell));
        // Code and tables take Tab themselves; a top-level list item
        // outdents out of its list.
        let model = editor.model();
        let tabs = code.is_some() || table;
        Self {
            link: editor.link_at_caret(),
            object,
            indent: tabs || model.can_indent(),
            outdent: tabs || model.can_outdent() || model.caret_list_ordered().is_some(),
            code,
            table,
            spelling,
            selection,
            marks,
        }
    }

    pub(crate) fn any(&self) -> bool {
        self.link.is_some() || self.object.is_some() || self.code.is_some() || self.table || self.spelling.is_some()
    }
}

/// Find (and replace) in the open note.
pub struct Find {
    pub query: Entity<InputState>,
    pub replace: Entity<InputState>,
    pub show_replace: bool,
    pub status: SearchStatus,
}

/// An editor action by name, as a hardware shortcut would send it.
fn editor_action(name: &str, window: &mut Window, cx: &mut App) {
    if let Ok(action) = cx.build_action(name, None) {
        window.dispatch_action(action, cx);
    }
}

/// The row of chips over the format bar: a 34 pt chip and 6 pt above and below.
pub(crate) const CHIPS_HEIGHT: Pixels = px(46.);

impl Washi {
    fn editor(&self, cx: &App) -> Option<Entity<BlockEditorState>> {
        Some(self.note.as_ref()?.read(cx).editor.clone())
    }

    pub fn format(&mut self, command: EditorCommand, cx: &mut Context<Self>) {
        let Some(editor) = self.editor(cx) else { return };
        if let Err(e) = editor.update(cx, |state, cx| state.run(command, cx)) {
            self.show_toast(tf("status.failed", &[("error", &format!("{e:?}"))]), cx);
        }
        if let Some(note) = self.note.clone() {
            self.chips = ContextChips::read(&note, false, cx);
            self.sync_chips_height(&note, cx);
        }
        cx.notify();
    }

    /// Outdent; an item already at the top level leaves its list and
    /// becomes a paragraph.
    fn outdent(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor(cx) else { return };
        let lift = {
            let model = editor.read(cx).model();
            let tabs = self.chips.code.is_some() || self.chips.table;
            (!tabs && !model.can_outdent()).then(|| model.caret_list_ordered()).flatten()
        };
        match lift {
            Some(ordered) => self.format(EditorCommand::ToggleList { ordered }, cx),
            None => self.format(EditorCommand::Outdent, cx),
        }
    }

    /// Paste: a picture alone goes into `assets/`; text goes through the
    /// editor's paste (which hands HTML to the note).
    pub fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if ios::pasteboard_text().is_none() {
            self.paste_picture_only(cx);
            return;
        }
        editor_action("block_editor::Paste", window, cx);
    }

    fn fix_spelling(&mut self, guess: Option<String>, learn: bool, cx: &mut Context<Self>) {
        let Some((block, range, word, _)) = self.chips.spelling.take() else { return };
        let Some(editor) = self.editor(cx) else { return };
        match guess {
            Some(guess) => editor.update(cx, |e, cx| e.replace_word(block, range, &guess, cx)),
            None => {
                if learn {
                    ios::learn(&word);
                } else {
                    ios::ignore(&word);
                }
                editor.update(cx, |e, cx| e.recheck_spelling(cx));
            }
        }
        cx.notify();
    }

    // ---- find -------------------------------------------------------------------

    pub fn open_find(&mut self, text: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.note.clone() else { return };
        if note.read(cx).is_source() {
            note.update(cx, |n, cx| n.toggle_source(window, cx));
        }
        let query = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t("find.placeholder")).default_value(text.clone().unwrap_or_default())
        });
        let replace = cx.new(|cx| InputState::new(window, cx).placeholder(t("find.replace_placeholder")));
        let subs = [
            cx.subscribe_in(&query, window, |this, input, event: &InputEvent, _, cx| match event {
                InputEvent::Change => {
                    let text = input.read(cx).value().to_string();
                    this.search(&text, cx);
                }
                InputEvent::PressEnter { .. } => this.find_step(true, cx),
                _ => {}
            }),
            cx.subscribe_in(&replace, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.replace_one(cx);
                }
            }),
        ];
        self._subscriptions.extend(subs);
        query.update(cx, |query, cx| query.focus(window, cx));
        self.find = Some(Find { query, replace, show_replace: false, status: SearchStatus::default() });
        if let Some(text) = text {
            self.search(&text, cx);
        }
        cx.notify();
    }

    fn search(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(editor) = self.editor(cx) else { return };
        let status = editor.update(cx, |e, cx| {
            let status = e.set_search(text, false, cx);
            if status.current.is_none() && status.total > 0 {
                e.search_step(true, cx)
            } else {
                status
            }
        });
        if let Some(find) = self.find.as_mut() {
            find.status = status;
        }
        cx.notify();
    }

    fn find_step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(editor) = self.editor(cx) else { return };
        let status = editor.update(cx, |e, cx| e.search_step(forward, cx));
        if let Some(find) = self.find.as_mut() {
            find.status = status;
        }
        cx.notify();
    }

    fn replace_one(&mut self, cx: &mut Context<Self>) {
        let (Some(editor), Some(find)) = (self.editor(cx), self.find.as_ref()) else { return };
        let with = find.replace.read(cx).value().to_string();
        let status = editor.update(cx, |e, cx| e.search_replace(&with, cx));
        if let Some(find) = self.find.as_mut() {
            find.status = status;
        }
        cx.notify();
    }

    fn replace_all(&mut self, cx: &mut Context<Self>) {
        let (Some(editor), Some(find)) = (self.editor(cx), self.find.as_ref()) else { return };
        let with = find.replace.read(cx).value().to_string();
        let count = editor.update(cx, |e, cx| e.search_replace_all(&with, cx));
        if let Some(find) = self.find.as_mut() {
            find.status = SearchStatus::default();
        }
        self.show_toast(tf("find.replaced", &[("n", &count)]), cx);
    }

    pub fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find = None;
        if let Some(editor) = self.editor(cx) {
            editor.update(cx, |e, cx| e.clear_search(cx));
        }
        window.blur(cx);
        cx.notify();
    }

    pub fn render_find(&self, find: &Find, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let count = match (find.status.current, find.status.total) {
            (_, 0) if !find.query.read(cx).value().is_empty() => t("find.no_results").to_string(),
            (_, 0) => String::new(),
            (Some(i), n) => tf("find.count", &[("i", &(i + 1)), ("n", &n)]),
            (None, n) => tf("find.total", &[("n", &n)]),
        };
        let field = |input: &Entity<InputState>| div().flex_1().min_w_0().child(Input::new(input).cleanable(true));
        div()
            .flex_none()
            .px(px(8.))
            .py(px(6.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .bg(theme.background)
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .row_dir()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        ui::icon_button("find-replace-toggle", if find.show_replace { "chevron-down" } else { ui::forward_chevron() }, theme.muted_foreground)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(find) = this.find.as_mut() {
                                    find.show_replace = !find.show_replace;
                                }
                                cx.notify();
                            })),
                    )
                    .child(field(&find.query))
                    .child(div().px(px(6.)).text_size(px(13.)).text_color(theme.muted_foreground).child(count))
                    .child(ui::icon_button("find-prev", "chevron-up", theme.primary).on_click(cx.listener(|this, _, _, cx| this.find_step(false, cx))))
                    .child(ui::icon_button("find-next", "chevron-down", theme.primary).on_click(cx.listener(|this, _, _, cx| this.find_step(true, cx))))
                    .child(ui::text_button("find-done", t("mobile.done"), &theme).on_click(cx.listener(|this, _, window, cx| this.close_find(window, cx)))),
            )
            .when(find.show_replace, |d| {
                d.child(
                    div()
                        .flex()
                        .row_dir()
                        .items_center()
                        .gap(px(8.))
                        .pad_s(px(44.))
                        .child(field(&find.replace))
                        .child(ui::chip("replace-one", t("find.replace"), false, &theme).on_click(cx.listener(|this, _, _, cx| this.replace_one(cx))))
                        .child(ui::chip("replace-all", t("find.replace_all"), false, &theme).on_click(cx.listener(|this, _, _, cx| this.replace_all(cx)))),
                )
            })
            .into_any_element()
    }

    // ---- over the keyboard -------------------------------------------------------

    /// Tells the note how much the chips row covers, after `self.chips` changed.
    pub fn sync_chips_height(&self, note: &Entity<Note>, cx: &mut Context<Self>) {
        let height = if self.chips.any() { CHIPS_HEIGHT } else { Pixels::ZERO };
        note.update(cx, |note, cx| note.set_chips_height(height, cx));
    }

    fn render_chips(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.chips.any() {
            return None;
        }
        let theme = cx.theme().clone();
        let mut row = div().id("chips").flex_none().h(CHIPS_HEIGHT).flex().row_dir().items_center().gap(px(8.)).px(px(10.)).overflow_x_scroll();
        if let Some((_, _, word, guesses)) = &self.chips.spelling {
            if guesses.is_empty() {
                row = row.child(div().text_size(px(15.)).text_color(theme.muted_foreground).child(t("spell.no_guesses")));
            }
            for (i, guess) in guesses.iter().enumerate() {
                let g = guess.clone();
                row = row.child(
                    ui::chip(("guess", i), guess.clone(), i == 0, &theme)
                        .on_click(cx.listener(move |this, _, _, cx| this.fix_spelling(Some(g.clone()), false, cx))),
                );
            }
            row = row
                .child(ui::chip("spell-learn", t("spell.learn"), false, &theme).on_click(cx.listener(|this, _, _, cx| this.fix_spelling(None, true, cx))))
                .child(ui::chip("spell-ignore", t("spell.ignore"), false, &theme).on_click(cx.listener(|this, _, _, cx| this.fix_spelling(None, false, cx))));
            let _ = word;
        }
        if let Some(url) = &self.chips.link {
            let open = url.clone();
            // A wiki link names a note and is edited in the text itself.
            let wiki = url.strip_prefix("wiki:").map(|name| SharedString::from(name.to_string()));
            row = row
                .child(
                    ui::chip("link-open", t("mobile.open_link"), true, &theme)
                        .child(ui::icon("external-link", 16., theme.primary_foreground))
                        .on_click(cx.listener(move |this, _, window, cx| this.follow_link(open.to_string(), window, cx))),
                )
                .when(wiki.is_none(), |row| {
                    row.child(
                        ui::chip("link-edit", t("mobile.edit_link"), false, &theme)
                            .on_click(cx.listener(|this, _, window, cx| this.edit_link(window, cx))),
                    )
                })
                .child(div().max_w(px(180.)).truncate().text_size(px(13.)).text_color(theme.muted_foreground).child(wiki.unwrap_or_else(|| url.clone())));
        }
        if let Some(object) = self.chips.object {
            row = row.child(
                ui::chip("object-edit", tf("mobile.edit_object", &[("what", &t(object))]), false, &theme)
                    .on_click(cx.listener(|this, _, window, cx| this.edit_link(window, cx))),
            );
        }
        if let Some(lang) = &self.chips.code {
            let label = if lang.is_empty() { t("code.language").to_string() } else { lang.clone() };
            row = row.child(
                ui::chip("code-lang", label, false, &theme)
                    .child(ui::icon("chevron-down", 16., theme.muted_foreground))
                    .on_click(cx.listener(|this, _, window, cx| this.pick_code_language(window, cx))),
            );
        }
        if self.chips.table {
            let edits: [(&str, &'static str, TableEdit); 4] = [
                ("row-add", "mobile.table.add_row", TableEdit::AddRowBelow),
                ("col-add", "mobile.table.add_column", TableEdit::AddColumnRight),
                ("row-del", "mobile.table.remove_row", TableEdit::RemoveRow),
                ("col-del", "mobile.table.remove_column", TableEdit::RemoveColumn),
            ];
            for (id, label, edit) in edits {
                row = row.child(
                    ui::chip(id, t(label), false, &theme)
                        .on_click(cx.listener(move |this, _, _, cx| this.format(EditorCommand::EditTable(edit.clone()), cx))),
                );
            }
        }
        Some(row.into_any_element())
    }

    pub fn render_format_bar(&mut self, _note: &Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom);
        let on = |kind: MarkKind| self.chips.marks.contains(&kind);
        let button = |id: &'static str, icon: &str, active: bool| {
            div()
                .id(id)
                .flex_none()
                .size(px(42.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .when(active, |d| d.bg(theme.secondary))
                .child(ui::icon(icon, 21., if active { theme.primary } else { theme.foreground }))
        };
        let sep = || div().flex_none().w(px(1.)).h(px(24.)).mx(px(4.)).bg(theme.border);
        let mut buttons = div()
            .id("format-buttons")
            .flex_1()
            .min_w_0()
            .flex()
            .row_dir()
            .items_center()
            .px(px(4.))
            .overflow_x_scroll()
            .child(button("undo", "undo-2", false).on_click(cx.listener(|this, _, _, cx| {
                if let Some(editor) = this.editor(cx) {
                    editor.update(cx, |e, cx| e.undo(cx));
                }
            })))
            .child(button("redo", "redo-2", false).on_click(cx.listener(|this, _, _, cx| {
                if let Some(editor) = this.editor(cx) {
                    editor.update(cx, |e, cx| e.redo(cx));
                }
            })))
            .child(sep());
        if self.chips.selection {
            buttons = buttons
                .child(button("cut", "scissors", false).on_click(cx.listener(|_, _, window, cx| editor_action("block_editor::Cut", window, cx))))
                .child(button("copy", "copy", false).on_click(cx.listener(|_, _, window, cx| editor_action("block_editor::Copy", window, cx))));
        }
        buttons = buttons
            .child(button("paste", "clipboard-paste", false).on_click(cx.listener(|this, _, window, cx| this.paste(window, cx))))
            .when(!self.chips.selection, |d| {
                d.child(button("select-all", "square-dashed-text", false).on_click(cx.listener(|_, _, window, cx| editor_action("block_editor::SelectAll", window, cx))))
            })
            .child(sep())
            .child(button("headings", "heading", false).on_click(cx.listener(|this, _, window, cx| {
                // A menu needs the room the keyboard takes; closing it brings the keyboard back.
                window.dismiss_virtual_keyboard();
                this.sheet = Some(Sheet::Headings);
                cx.notify();
            })))
            .child(button("bold", "bold", on(MarkKind::Bold)).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleMark(MarkKind::Bold), cx))))
            .child(button("italic", "italic", on(MarkKind::Italic)).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleMark(MarkKind::Italic), cx))))
            .child(
                button("strike", "strikethrough", on(MarkKind::Strikethrough))
                    .on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleMark(MarkKind::Strikethrough), cx))),
            )
            .child(
                button("highlight", "highlighter", on(MarkKind::Highlight))
                    .on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleMark(MarkKind::Highlight), cx))),
            )
            .child(button("code", "code", on(MarkKind::Code)).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleMark(MarkKind::Code), cx))))
            .child(button("link", "link", self.chips.link.is_some()).on_click(cx.listener(|this, _, window, cx| this.edit_link(window, cx))))
            .child(sep())
            .child(button("bullets", "list", false).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleList { ordered: false }, cx))))
            .child(button("numbers", "list-ordered", false).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleList { ordered: true }, cx))))
            .child(button("tasks", "list-todo", false).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleTask, cx))))
            .child(button("quote", "text-quote", false).on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::ToggleBlockquote, cx))))
            .child(
                button("outdent", "list-indent-decrease", false)
                    .when(!self.chips.outdent, |d| d.opacity(0.35))
                    .on_click(cx.listener(|this, _, _, cx| this.outdent(cx))),
            )
            .child(
                button("indent", "list-indent-increase", false)
                    .when(!self.chips.indent, |d| d.opacity(0.35))
                    .on_click(cx.listener(|this, _, _, cx| this.format(EditorCommand::Indent, cx))),
            )
            .child(sep())
            .child(button("insert", "plus", false).on_click(cx.listener(|this, _, window, cx| {
                window.dismiss_virtual_keyboard();
                this.sheet = Some(Sheet::Insert);
                cx.notify();
            })));
        div()
            .flex_none()
            .absolute()
            // Swipes on the bar scroll the bar, not the note under it.
            .occlude()
            .map(|d| self.span_keyboard_bar(d, px(0.), self.note_by_rail(window), window))
            .bottom(bottom)
            .bg(theme.background)
            .border_t_1()
            .border_color(theme.border)
            .flex()
            .flex_col()
            .children(self.render_chips(cx))
            .child(
                div()
                    .h(px(48.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .child(buttons)
                    .child(div().flex_none().w(px(1.)).h(px(28.)).bg(theme.border))
                    .child(ui::icon_button("hide-keyboard", "keyboard-off", theme.primary).on_click(cx.listener(|_, _, window, cx| {
                        window.blur(cx);
                        cx.notify();
                    }))),
            )
            .into_any_element()
    }

    /// Spans a bar over the keyboard across the note, `pad` in from its
    /// ends. On the iPhone Duo it runs on under the status column beside the
    /// note, its last button under the rail's buttons.
    /// `by_rail`: the bar's pane is the one beside the Duo's status column.
    fn span_keyboard_bar(&self, bar: Div, pad: Pixels, by_rail: bool, window: &Window) -> Div {
        let bar = bar.left_0().right_0().pl(pad).pr(pad);
        let Some(slot) = ui::bar_slots(window).side else {
            return bar;
        };
        // The list (in Arabic and Hebrew) or the other pane of a split view
        // is beside the column, not this bar.
        if !by_rail {
            return bar;
        }
        let viewport = window.viewport_size();
        let safe = window.insets().safe_area;
        let on_right = slot.center().x > viewport.width / 2.;
        // A 44-pt button centred under the rail.
        let button = px(22.);
        if on_right {
            bar.right(-safe.right).pr((viewport.width - slot.center().x - button).max(pad))
        } else {
            bar.left(-safe.left).pl((slot.center().x - button).max(pad))
        }
    }

    /// Over the keyboard in source mode or a field: just "hide".
    pub fn render_keyboard_bar(&mut self, by_rail: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom);
        div()
            .absolute()
            .occlude()
            .map(|d| self.span_keyboard_bar(d, px(4.), by_rail, window))
            .bottom(bottom)
            .h(px(44.))
            .bg(theme.background)
            .border_t_1()
            .border_color(theme.border)
            .flex()
            .row_dir()
            .items_center()
            .child(ui::icon_button("undo-src", "undo-2", theme.foreground).on_click(cx.listener(|_, _, window, cx| editor_action("input::Undo", window, cx))))
            .child(ui::icon_button("redo-src", "redo-2", theme.foreground).on_click(cx.listener(|_, _, window, cx| editor_action("input::Redo", window, cx))))
            .child(div().flex_1())
            .child(ui::icon_button("hide-keyboard", "keyboard-off", theme.primary).on_click(cx.listener(|_, _, window, cx| {
                window.blur(cx);
                cx.notify();
            })))
            .into_any_element()
    }

    /// At the bottom of a note while reading.
    /// The note's tools where the iPhone Duo keeps them (its rail or the row
    /// beside the status icons): find, outline, share and the menu, as many
    /// as `room` holds (two while typing: the rail is short then). Share
    /// goes first, then outline, then find; the menu, which has them all,
    /// stays the longest.
    pub fn note_tools(&mut self, room: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let mut tools = Vec::new();
        if room >= 2 {
            tools.push(
                ui::icon_button("find", "text-search", theme.primary)
                    .on_click(cx.listener(|this, _, window, cx| this.open_find(None, window, cx)))
                    .into_any_element(),
            );
        }
        if room >= 3 {
            tools.push(
                ui::icon_button("outline", "list-tree", theme.primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sheet = Some(Sheet::Outline);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        if room >= 4 {
            tools.push(ui::icon_button("share", "share", theme.primary).on_click(cx.listener(|this, _, _, cx| this.share_note(cx))).into_any_element());
        }
        if room == 0 {
            return tools;
        }
        tools.push(
            ui::icon_button("note-menu", "ellipsis", theme.primary)
                .on_click(cx.listener(|this, _, window, cx| {
                    window.blur(cx);
                    this.sheet = Some(Sheet::NoteMenu);
                    cx.notify();
                }))
                .into_any_element(),
        );
        tools
    }

    fn share_note(&mut self, cx: &mut Context<Self>) {
        if let Some(note) = self.note.clone() {
            note.update(cx, |n, cx| n.save_now(cx));
            ios::share_files(&[note.read(cx).path.clone()]);
        }
    }

    pub fn render_note_toolbar(&mut self, note: &Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let insets = window.insets();
        let words = note_stats(note, cx);
        div()
            .absolute()
            .occlude()
            .left_0()
            .right_0()
            .bottom_0()
            .pb(insets.ime.bottom.max(insets.safe_area.bottom))
            .bg(theme.background)
            .border_t_1()
            .border_color(theme.border)
            .child(
                div()
                    .h(px(48.))
                    .px(px(8.))
                    .flex()
                    .row_dir()
                    .items_center()
                    .child(ui::icon_button("outline", "list-tree", theme.primary).on_click(cx.listener(|this, _, _, cx| {
                        this.sheet = Some(Sheet::Outline);
                        cx.notify();
                    })))
                    .child(div().flex_1().text_center().text_size(px(13.)).text_color(theme.muted_foreground).child(words))
                    .child(ui::icon_button("share", "share", theme.primary).on_click(cx.listener(|this, _, _, cx| this.share_note(cx))))
                    // The Duo's rail has New Note at its foot already.
                    .when(ui::bar_slots(window).side.is_none(), |d| {
                        d.child(ui::icon_button("new-note-here", "square-pen", theme.primary).on_click(cx.listener(|this, _, window, cx| this.new_note(window, cx))))
                    }),
            )
            .into_any_element()
    }

    /// The completion list, over the format bar.
    pub fn render_completion(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let completion = self.completion.as_ref()?;
        let insets = window.insets();
        let bottom = insets.ime.bottom.max(insets.safe_area.bottom) + px(56.);
        let list = completion.render(
            {
                let this = cx.entity().downgrade();
                move |index, window, cx| {
                    let _ = this.update(cx, |this, cx| this.accept_completion(index, window, cx));
                }
            },
            cx,
        );
        Some(div().absolute().left(px(12.)).right(px(12.)).bottom(bottom).flex().row_dir().child(list).into_any_element())
    }
}

/// The note's word count and reading time: in its toolbar, or under its
/// title on the iPhone Duo, which has no toolbar.
pub fn note_stats(note: &Entity<Note>, cx: &App) -> String {
    let stats = note.read(cx).stats(cx);
    let minutes = stats.words.div_ceil(200).max(1);
    tf("mobile.stats", &[("words", &stats.words), ("minutes", &minutes)])
}
