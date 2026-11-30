//! What the WYSIWYG view can't edit in place, edited in a small panel under
//! it: a link's address, a picture's address and description, the source of
//! an HTML block or inline tag (front matter too).
//!
//! It shows by itself when the caret is in a link or an image / HTML block
//! is selected (a click selects them), and with ⌘K, which also makes a new
//! link. Its fields take focus only when clicked or with ⌘K, so typing in
//! the document goes on undisturbed. ↩ applies (⌘↩ in a source box), Esc
//! closes.

use gpui_kit::component::{ActiveTheme, Sizable as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::t;
use markdown_editor::{BlockEditorState, BlockSelection, CaretObject};

use crate::document::{Document, DocumentEvent};

pub struct Inspector {
    /// `None`: a new link (⌘K with no link at the caret).
    pub object: Option<CaretObject>,
    editor: Entity<BlockEditorState>,
    doc: WeakEntity<Document>,
    url: Entity<InputState>,
    alt: Entity<InputState>,
    source: Entity<TextareaState>,
    _subscriptions: Vec<Subscription>,
}

impl Inspector {
    pub fn new(
        object: Option<CaretObject>,
        editor: Entity<BlockEditorState>,
        doc: WeakEntity<Document>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (url, alt, source) = match &object {
            Some(CaretObject::Link { url }) => (url.to_string(), String::new(), String::new()),
            Some(CaretObject::Image { url, alt, .. }) => (url.clone(), alt.clone(), String::new()),
            Some(CaretObject::Atom { source, .. } | CaretObject::Block { source, .. }) => {
                (String::new(), String::new(), source.clone())
            }
            None => Default::default(),
        };
        let url_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t("inspector.url_placeholder"))
                .default_value(url)
        });
        let alt_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t("inspector.alt_placeholder"))
                .default_value(alt)
        });
        let source_input = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).auto_grow(1, 14);
            state.set_value(source, window, cx);
            state
        });
        let on_line = |this: &mut Self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>| {
            if let InputEvent::PressEnter { .. } = event {
                this.apply(window, cx);
            }
        };
        let subscriptions = vec![
            cx.subscribe_in(&url_input, window, on_line),
            cx.subscribe_in(&alt_input, window, on_line),
            cx.subscribe_in(&source_input, window, |this, _, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { secondary: true, .. } = event {
                    this.apply(window, cx);
                }
            }),
        ];
        Self {
            object,
            editor,
            doc,
            url: url_input,
            alt: alt_input,
            source: source_input,
            _subscriptions: subscriptions,
        }
    }

    /// The panel's first field, to put the caret in (⌘K).
    pub fn first_field(&self, cx: &App) -> FocusHandle {
        match &self.object {
            Some(CaretObject::Atom { .. } | CaretObject::Block { .. }) => self.source.read(cx).focus_handle(cx),
            _ => self.url.read(cx).focus_handle(cx),
        }
    }

    /// Where it goes: under the caret, or under a selected block.
    pub fn anchor(&self, cx: &App) -> Option<Point<Pixels>> {
        let editor = self.editor.read(cx);
        match &self.object {
            Some(CaretObject::Block { block, .. }) => {
                let (_, bottom) = editor.block_y_range(*block)?;
                let content = editor.content_bounds()?;
                Some(point(content.left(), bottom + px(6.)))
            }
            _ => {
                let caret = editor.caret_bounds()?;
                Some(point(caret.left(), caret.bottom() + px(6.)))
            }
        }
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_string();
        let editor = self.editor.clone();
        match self.object.clone() {
            Some(CaretObject::Link { .. }) => {
                editor.update(cx, |state, cx| state.set_link(Some(&url).filter(|u| !u.is_empty()).map(|u| u.as_str()), cx));
            }
            None => {
                if url.is_empty() {
                    return self.close(window, cx);
                }
                let collapsed = matches!(editor.read(cx).selection(), BlockSelection::Text { anchor, head } if anchor == head);
                editor.update(cx, |state, cx| {
                    if collapsed {
                        // No text to link: the address is the text.
                        let markdown = format!("[{}]({})", escape_text(&url), destination(&url));
                        if let Ok(capture) = state.capture_caret() {
                            let _ = state.replace_captured_markdown(&capture, &markdown, cx);
                        }
                    } else {
                        state.set_link(Some(&url), cx);
                    }
                });
            }
            Some(object @ CaretObject::Image { .. }) => {
                let alt = self.alt.read(cx).value().trim().to_string();
                let title = match &object {
                    CaretObject::Image { title, .. } => title.clone(),
                    _ => None,
                };
                let markdown = image_markdown(&url, &alt, title.as_deref());
                editor.update(cx, |state, cx| state.replace_object(&object, &markdown, cx));
            }
            Some(object @ (CaretObject::Atom { .. } | CaretObject::Block { .. })) => {
                let source = self.source.read(cx).value().to_string();
                editor.update(cx, |state, cx| state.replace_object(&object, source.trim_end(), cx));
            }
        }
        self.close(window, cx);
    }

    fn remove_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| state.set_link(None, cx));
        self.close(window, cx);
    }

    fn open(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let url = match &self.object {
            Some(CaretObject::Link { url }) => url.clone(),
            Some(CaretObject::Image { url, .. }) => url.clone().into(),
            _ => return,
        };
        let _ = self.doc.update(cx, |_, cx| cx.emit(DocumentEvent::LinkClicked(url)));
    }

    /// Hide it and give the document back its caret.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doc = self.doc.clone();
        window.defer(cx, move |window, cx| {
            if let Some(doc) = doc.upgrade() {
                doc.update(cx, |doc, cx| {
                    doc.inspector = None;
                    cx.notify();
                });
                Document::focus(&doc, window, cx);
            }
        });
    }
}

/// `![alt](url "title")`, with what Markdown needs escaped.
pub fn image_markdown(url: &str, alt: &str, title: Option<&str>) -> String {
    let title = title
        .filter(|t| !t.is_empty())
        .map(|t| format!(" \"{}\"", t.replace('"', "\\\"")))
        .unwrap_or_default();
    format!("![{}]({}{title})", escape_text(alt), destination(url))
}

pub(crate) fn escape_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]")
}

/// A link destination: in `<…>` when it has spaces or parentheses.
pub(crate) fn destination(url: &str) -> String {
    if url.contains([' ', '(', ')', '<', '>']) {
        format!("<{}>", url.replace('<', "%3C").replace('>', "%3E"))
    } else {
        url.to_string()
    }
}

fn button(id: &'static str, label: &'static str, primary: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    div()
        .id(id)
        .flex_none()
        .px(px(9.))
        .py(px(3.))
        .rounded(px(6.))
        .text_size(px(12.))
        .cursor_pointer()
        .when(primary, |d| d.bg(theme.primary).text_color(theme.primary_foreground).hover(|s| s.bg(theme.primary_hover)))
        .when(!primary, |d| d.border_1().border_color(theme.border).hover(|s| s.bg(theme.secondary_hover)))
        .child(label)
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let label = |text: &'static str| div().w(px(78.)).flex_none().text_size(px(12.)).text_color(theme.muted_foreground).child(text);
        let field = |input: &Entity<InputState>| div().flex_1().min_w_0().child(Input::new(input).small());
        let mut card = div()
            .id("inspector")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.close(window, cx);
                }
            }))
            .w(px(520.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow_lg();
        match &self.object {
            Some(CaretObject::Link { .. }) | None => {
                let is_new = self.object.is_none();
                card = card.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .child(label(t("inspector.link")))
                        .child(field(&self.url))
                        .when(!is_new, |d| {
                            d.child(button("inspector-open", t("inspector.open"), false, cx).on_click(cx.listener(|this, _, window, cx| this.open(window, cx))))
                                .child(
                                    button("inspector-remove", t("inspector.remove_link"), false, cx)
                                        .on_click(cx.listener(|this, _, window, cx| this.remove_link(window, cx))),
                                )
                        })
                        .when(is_new, |d| {
                            d.child(button("inspector-apply", t("inspector.apply"), true, cx).on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))))
                        }),
                );
            }
            Some(CaretObject::Image { .. }) => {
                card = card
                    .child(div().flex().flex_row().items_center().gap(px(6.)).child(label(t("inspector.image"))).child(field(&self.url)))
                    .child(div().flex().flex_row().items_center().gap(px(6.)).child(label(t("inspector.alt"))).child(field(&self.alt)))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap(px(6.))
                            .child(button("inspector-open", t("inspector.open"), false, cx).on_click(cx.listener(|this, _, window, cx| this.open(window, cx))))
                            .child(button("inspector-apply", t("inspector.apply"), true, cx).on_click(cx.listener(|this, _, window, cx| this.apply(window, cx)))),
                    );
            }
            Some(CaretObject::Atom { .. } | CaretObject::Block { .. }) => {
                card = card
                    .w(px(560.))
                    .child(div().text_size(px(12.)).text_color(theme.muted_foreground).child(t("inspector.source")))
                    .child(
                        div()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(theme.border)
                            .px(px(6.))
                            .py(px(4.))
                            .font_family("Menlo")
                            .child(Textarea::new(&self.source).appearance(false).text_size(px(12.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(div().flex_1().text_size(px(11.)).text_color(theme.muted_foreground).child(t("inspector.source_hint")))
                            .child(button("inspector-cancel", t("inspector.cancel"), false, cx).on_click(cx.listener(|this, _, window, cx| this.close(window, cx))))
                            .child(button("inspector-apply", t("inspector.apply"), true, cx).on_click(cx.listener(|this, _, window, cx| this.apply(window, cx)))),
                    );
            }
        }
        card
    }
}

#[cfg(test)]
mod tests {
    use super::image_markdown;

    #[test]
    fn image_markdown_escapes() {
        assert_eq!(image_markdown("a.png", "Logo", None), "![Logo](a.png)");
        assert_eq!(image_markdown("my pic.png", "a [b]", Some("T \"x\"")), "![a \\[b\\]](<my pic.png> \"T \\\"x\\\"\")");
    }
}
