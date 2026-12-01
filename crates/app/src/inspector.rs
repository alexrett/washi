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
    /// An inline `<img>` tag: edited as a picture, not as HTML source.
    img_tag: bool,
    /// The picture's `width` (`50%`, `320`), if it has one.
    width: Option<String>,
    /// A web picture is being downloaded into `assets/`.
    saving: bool,
    error: Option<String>,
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
        // An inline `<img>`: its address, description and width.
        let img = match &object {
            Some(CaretObject::Atom { source, .. } | CaretObject::Block { source, .. }) => lone_img(source),
            _ => None,
        };
        let width = img.as_ref().and_then(|t| t.attr("width").map(str::to_string));
        let (url, alt, source) = match (&object, &img) {
            (_, Some(tag)) => (
                tag.attr("src").unwrap_or_default().to_string(),
                tag.attr("alt").unwrap_or_default().to_string(),
                String::new(),
            ),
            (Some(CaretObject::Link { url }), _) => (url.to_string(), String::new(), String::new()),
            (Some(CaretObject::Image { url, alt, .. }), _) => (url.clone(), alt.clone(), String::new()),
            (Some(CaretObject::Atom { source, .. } | CaretObject::Block { source, .. }), _) => {
                (String::new(), String::new(), source.clone())
            }
            (None, _) => Default::default(),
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
            img_tag: img.is_some(),
            width,
            saving: false,
            error: None,
            _subscriptions: subscriptions,
        }
    }

    /// A picture: Markdown `![]()` or an inline `<img>`.
    fn is_picture(&self) -> bool {
        self.img_tag || matches!(self.object, Some(CaretObject::Image { .. }))
    }

    /// Set the picture's width (`None`: its own size) and apply.
    fn set_width(&mut self, width: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        self.width = width.map(str::to_string);
        self.apply(window, cx);
    }

    /// The panel's first field, to put the caret in (⌘K).
    pub fn first_field(&self, cx: &App) -> FocusHandle {
        if self.img_tag {
            return self.url.read(cx).focus_handle(cx);
        }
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
        if self.is_picture()
            && let Some(object) = self.object.clone()
        {
            let alt = self.alt.read(cx).value().trim().to_string();
            let title = match &object {
                CaretObject::Image { title, .. } => title.clone(),
                _ => None,
            };
            let markdown = match &self.width {
                Some(width) => img_tag(&url, &alt, width),
                None => image_markdown(&url, &alt, title.as_deref()),
            };
            editor.update(cx, |state, cx| state.replace_object(&object, &markdown, cx));
            self.close(window, cx);
            return;
        }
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

    /// A web picture: download it into `assets/` and point at the copy.
    fn save_locally(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_string();
        let doc = self.doc.upgrade().and_then(|d| d.read(cx).path.clone());
        self.saving = true;
        cx.notify();
        let task = cx.background_spawn(async move { crate::document::save_web_picture(&url, doc.as_deref()) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.saving = false;
                match result {
                    Ok(link) => {
                        this.url.update(cx, |u, cx| u.set_value(link, window, cx));
                        this.apply(window, cx);
                    }
                    Err(e) => {
                        this.error = Some(e);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn open(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.img_tag {
            let url = SharedString::from(self.url.read(cx).value().to_string());
            let _ = self.doc.update(cx, |_, cx| cx.emit(DocumentEvent::LinkClicked(url)));
            return;
        }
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

/// The `<img>` tag `source` is made of, if that is all it is.
pub fn lone_img(source: &str) -> Option<note_core::html::Element> {
    let source = source.trim();
    if !source.to_ascii_lowercase().starts_with("<img") || source[1..].contains('<') {
        return None;
    }
    note_core::html::parse_tag(source).filter(|(tag, closing)| tag.tag == "img" && !closing).map(|(tag, _)| tag)
}

/// `<img src alt width>`: a picture with a size (as GitHub reads it).
pub fn img_tag(url: &str, alt: &str, width: &str) -> String {
    let attr = |v: &str| v.replace('&', "&amp;").replace('"', "&quot;");
    format!("<img src=\"{}\" alt=\"{}\" width=\"{}\">", attr(url), attr(alt), attr(width))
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
            _ if self.is_picture() => {
                let current = self.width.clone();
                let web = {
                    let url = self.url.read(cx).value().trim().to_ascii_lowercase();
                    url.starts_with("http://") || url.starts_with("https://")
                };
                let size = |id: &'static str, label: &'static str, value: Option<&'static str>| {
                    let on = current.as_deref() == value;
                    button(id, label, on, cx).on_click(cx.listener(move |this, _, window, cx| this.set_width(value, window, cx)))
                };
                card = card
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(label(t("inspector.size")))
                            .child(size("size-own", t("inspector.size_original"), None))
                            .child(size("size-25", "25%", Some("25%")))
                            .child(size("size-50", "50%", Some("50%")))
                            .child(size("size-75", "75%", Some("75%")))
                            .child(size("size-100", "100%", Some("100%"))),
                    )
                    .child(div().flex().flex_row().items_center().gap(px(6.)).child(label(t("inspector.image"))).child(field(&self.url)))
                    .child(div().flex().flex_row().items_center().gap(px(6.)).child(label(t("inspector.alt"))).child(field(&self.alt)))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap(px(6.))
                            .children(self.error.clone().map(|e| {
                                div().flex_1().min_w_0().truncate().text_size(px(11.)).text_color(theme.danger).child(e)
                            }))
                            .when(web, |d| {
                                d.child(
                                    button("inspector-save-copy", if self.saving { t("inspector.saving") } else { t("inspector.save_copy") }, false, cx)
                                        .tooltip(crate::tip::tip(t("inspector.save_copy_hint"), None))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            if !this.saving {
                                                this.save_locally(window, cx);
                                            }
                                        })),
                                )
                            })
                            .child(button("inspector-open", t("inspector.open"), false, cx).on_click(cx.listener(|this, _, window, cx| this.open(window, cx))))
                            .child(button("inspector-apply", t("inspector.apply"), true, cx).on_click(cx.listener(|this, _, window, cx| this.apply(window, cx)))),
                    );
            }
            Some(CaretObject::Image { .. }) => {}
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
