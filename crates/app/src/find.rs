//! The find and replace bar over the document (⌘F, ⌥⌘F).
//!
//! It searches as you type, from the caret on, and highlights every match;
//! ↩ / ⇧↩ (or ⌘G / ⇧⌘G) go to the next and previous one. Replace takes the
//! current match and moves on; Replace All is one undo step. It follows the
//! active tab, and Esc closes it and puts the caret back in the document,
//! on the last match.

use washi_shared::direction::Mirror as _;
use crate::forward_chevron;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use markdown_editor::SearchStatus;

use crate::actions::{FindNext, FindPrevious};
use crate::document::{Document, DocumentEvent};
use crate::tip::tip;

pub enum FindEvent {
    /// Esc or ×: the workspace hides the bar and focuses the document.
    Close,
}

impl EventEmitter<FindEvent> for FindBar {}

pub struct FindBar {
    doc: WeakEntity<Document>,
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    case_sensitive: bool,
    pub replace: bool,
    status: SearchStatus,
    /// "Replaced 12": shown until the next search.
    replaced: Option<usize>,
    _doc_subscription: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl FindBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t("find.placeholder")));
        let replacement = cx.new(|cx| InputState::new(window, cx).placeholder(t("find.replace_placeholder")));
        let subscriptions = vec![
            cx.subscribe_in(&query, window, |this, _, event: &InputEvent, _, cx| match event {
                InputEvent::Change => this.search(cx),
                InputEvent::PressEnter { shift, .. } => this.step(!shift, cx),
                _ => {}
            }),
            cx.subscribe_in(&replacement, window, |this, _, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { secondary, .. } = event {
                    if *secondary {
                        this.replace_all(window, cx);
                    } else {
                        this.replace_one(window, cx);
                    }
                }
            }),
        ];
        Self {
            doc: WeakEntity::new_invalid(),
            query,
            replacement,
            case_sensitive: false,
            replace: false,
            status: SearchStatus::default(),
            replaced: None,
            _doc_subscription: None,
            _subscriptions: subscriptions,
        }
    }

    /// Search `doc` (the active tab) from now on.
    pub fn set_document(&mut self, doc: &Entity<Document>, cx: &mut Context<Self>) {
        if self.doc.upgrade().as_ref() == Some(doc) {
            return;
        }
        if let Some(old) = self.doc.upgrade() {
            old.update(cx, |d, cx| d.end_find(cx));
        }
        self.doc = doc.downgrade();
        // Edits move the matches: keep the count right.
        self._doc_subscription = Some(cx.subscribe(doc, |this, doc, event: &DocumentEvent, cx| {
            if matches!(event, DocumentEvent::Edited | DocumentEvent::CaretMoved) {
                this.status = doc.update(cx, |d, cx| d.find_status(cx));
                cx.notify();
            }
        }));
        self.search(cx);
    }

    /// Show it with the caret in the query, all selected; `text` (the
    /// document's selection) replaces the query.
    pub fn show(&mut self, replace: bool, text: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.replace = self.replace || replace;
        if let Some(text) = text {
            self.query.update(cx, |q, cx| q.set_value(text, window, cx));
        }
        let field = if replace && !self.query.read(cx).value().is_empty() { &self.replacement } else { &self.query };
        field.update(cx, |f, cx| {
            f.focus(window, cx);
            f.select_all(window, cx);
        });
        self.search(cx);
        cx.notify();
    }

    /// Search for `query` without taking the caret (a folder-search result
    /// was opened).
    pub fn set_query(&mut self, query: &str, case_sensitive: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.case_sensitive = case_sensitive;
        self.query.update(cx, |q, cx| q.set_value(query.to_string(), window, cx));
        self.search(cx);
    }

    /// Run the query again (the document or its view changed).
    pub fn search(&mut self, cx: &mut Context<Self>) {
        self.replaced = None;
        let query = self.query.read(cx).value().to_string();
        let case = self.case_sensitive;
        if let Some(doc) = self.doc.upgrade() {
            // A changed view (source mode) needs the query set anew.
            doc.update(cx, |d, cx| {
                d.end_find(cx);
            });
            self.status = doc.update(cx, |d, cx| d.find(&query, case, cx));
        }
        cx.notify();
    }

    pub fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(doc) = self.doc.upgrade() {
            self.status = doc.update(cx, |d, cx| d.find_step(forward, cx));
            cx.notify();
        }
    }

    fn replace_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.replacement.read(cx).value().to_string();
        if let Some(doc) = self.doc.upgrade() {
            self.status = doc.update(cx, |d, cx| d.replace_match(&text, window, cx));
            cx.notify();
        }
    }

    fn replace_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.replacement.read(cx).value().to_string();
        if let Some(doc) = self.doc.upgrade() {
            let count = doc.update(cx, |d, cx| d.replace_all_matches(&text, window, cx));
            self.status = doc.update(cx, |d, cx| d.find_status(cx));
            self.replaced = Some(count);
            cx.notify();
        }
    }

    fn toggle_case(&mut self, cx: &mut Context<Self>) {
        self.case_sensitive = !self.case_sensitive;
        self.search(cx);
    }

    /// Clear the highlights (the bar is going away).
    pub fn end(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.doc.upgrade() {
            doc.update(cx, |d, cx| d.end_find(cx));
        }
        self.doc = WeakEntity::new_invalid();
        self._doc_subscription = None;
    }
}

fn small_button(id: &'static str, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    div()
        .id(id)
        .flex_none()
        .h(px(24.))
        .min_w(px(24.))
        .px(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .text_size(px(12.))
        .cursor_pointer()
        .text_color(theme.muted_foreground)
        .hover(|s| s.bg(theme.secondary_hover).text_color(theme.foreground))
}

impl Render for FindBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let has_query = !self.query.read(cx).value().is_empty();
        let count = match (self.replaced, self.status) {
            (Some(n), _) => tf("find.replaced", &[("n", &n)]),
            (None, SearchStatus { total: 0, .. }) if has_query => t("find.no_results").to_string(),
            (None, SearchStatus { total: 0, .. }) => String::new(),
            (None, SearchStatus { current: Some(i), total }) => tf("find.count", &[("i", &(i + 1)), ("n", &total)]),
            (None, SearchStatus { current: None, total }) => tf("find.total", &[("n", &total)]),
        };
        let nothing = has_query && self.status.total == 0 && self.replaced.is_none();
        let field = |input: &Entity<InputState>| div().flex_1().min_w_0().child(Input::new(input).small());
        let find_row = div()
            .flex()
            .row_dir()
            .items_center()
            .gap(px(4.))
            .child(
                small_button("find-toggle-replace", cx)
                    .tooltip(tip(t("find.toggle_replace"), None))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.replace = !this.replace;
                        if this.replace {
                            this.replacement.update(cx, |f, cx| f.focus(window, cx));
                        }
                        cx.notify();
                    }))
                    .child(Icon::new(if self.replace { IconName::ChevronDown } else { forward_chevron() }).size(px(14.))),
            )
            .child(field(&self.query))
            .child(
                small_button("find-case", cx)
                    .tooltip(tip(t("find.match_case"), None))
                    .when(self.case_sensitive, |d| d.bg(theme.secondary).text_color(theme.foreground))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_case(cx)))
                    .child(Icon::new(IconName::CaseSensitive).size(px(15.))),
            )
            .child(
                div()
                    .w(px(96.))
                    .flex_none()
                    .text_size(px(11.5))
                    .text_center()
                    .truncate()
                    .text_color(if nothing { theme.danger } else { theme.muted_foreground })
                    .child(count),
            )
            .child(
                small_button("find-prev", cx)
                    .tooltip(tip(t("find.previous"), Some(Box::new(FindPrevious))))
                    .on_click(cx.listener(|this, _, _, cx| this.step(false, cx)))
                    .child(Icon::new(IconName::ChevronUp).size(px(14.))),
            )
            .child(
                small_button("find-next", cx)
                    .tooltip(tip(t("find.next"), Some(Box::new(FindNext))))
                    .on_click(cx.listener(|this, _, _, cx| this.step(true, cx)))
                    .child(Icon::new(IconName::ChevronDown).size(px(14.))),
            )
            .child(
                small_button("find-close", cx)
                    .tooltip(tip(t("find.close"), None))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(FindEvent::Close)))
                    .child(Icon::new(IconName::Close).size(px(14.))),
            );
        let replace_row = self.replace.then(|| {
            div()
                .flex()
                .row_dir()
                .items_center()
                .gap(px(4.))
                .child(div().w(px(24.)).flex_none())
                .child(field(&self.replacement))
                .child(
                    small_button("find-replace-one", cx)
                        .border_1()
                        .border_color(theme.border)
                        .on_click(cx.listener(|this, _, window, cx| this.replace_one(window, cx)))
                        .child(t("find.replace")),
                )
                .child(
                    small_button("find-replace-all", cx)
                        .border_1()
                        .border_color(theme.border)
                        .tooltip(tip(t("find.replace_all_hint"), None))
                        .on_click(cx.listener(|this, _, window, cx| this.replace_all(window, cx)))
                        .child(t("find.replace_all")),
                )
        });
        div()
            .id("find-bar")
            .flex_none()
            .flex()
            .row_dir()
            .justify_center()
            .px(px(12.))
            .py(px(6.))
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.background)
            .capture_key_down(cx.listener(|_, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.emit(FindEvent::Close);
                }
            }))
            .child(
                div()
                    .w_full()
                    .max_w(px(640.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(find_row)
                    .children(replace_row),
            )
    }
}
