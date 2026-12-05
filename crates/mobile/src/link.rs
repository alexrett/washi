//! The sheet that edits what the page can't edit in place: a link's
//! address, a picture's address, description and size, the source of an
//! HTML block or tag. The phone's version of the desktop inspector.

use crate::ui::Mirror as _;
use std::path::PathBuf;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::t;
use markdown_editor::{BlockEditorState, BlockSelection, CaretObject};
use washi_shared::markup::{destination, escape_text, image_markdown, img_tag, lone_img};

use crate::ui::{self, ButtonKind};

pub enum LinkEvent {
    /// Closed (applied or not).
    Done,
    /// Follow this address.
    Open(SharedString),
}

impl EventEmitter<LinkEvent> for LinkSheet {}

pub struct LinkSheet {
    /// `None`: a new link.
    object: Option<CaretObject>,
    editor: Entity<BlockEditorState>,
    dir: Option<PathBuf>,
    url: Entity<InputState>,
    alt: Entity<InputState>,
    source: Entity<TextareaState>,
    img_tag: bool,
    width: Option<String>,
    saving: bool,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl LinkSheet {
    pub fn new(
        object: Option<CaretObject>,
        editor: Entity<BlockEditorState>,
        dir: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
        let url_input = cx.new(|cx| InputState::new(window, cx).placeholder(t("inspector.url_placeholder")).default_value(url));
        let alt_input = cx.new(|cx| InputState::new(window, cx).placeholder(t("inspector.alt_placeholder")).default_value(alt));
        let source_input = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).auto_grow(3, 12);
            state.set_value(source, window, cx);
            state
        });
        let on_enter = |this: &mut Self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>| {
            if let InputEvent::PressEnter { .. } = event {
                this.apply(window, cx);
            }
        };
        let subscriptions = vec![cx.subscribe_in(&url_input, window, on_enter), cx.subscribe_in(&alt_input, window, on_enter)];
        let sheet = Self {
            object,
            editor,
            dir,
            url: url_input,
            alt: alt_input,
            source: source_input,
            img_tag: img.is_some(),
            width,
            saving: false,
            error: None,
            _subscriptions: subscriptions,
        };
        // A new link: straight to typing its address.
        if sheet.object.is_none() {
            sheet.url.update(cx, |url, cx| url.focus(window, cx));
        }
        sheet
    }

    fn is_picture(&self) -> bool {
        self.img_tag || matches!(self.object, Some(CaretObject::Image { .. }))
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
            return self.close(window, cx);
        }
        match self.object.clone() {
            Some(CaretObject::Link { .. }) => {
                editor.update(cx, |state, cx| state.set_link(Some(url.as_str()).filter(|u| !u.is_empty()), cx));
            }
            None => {
                if !url.is_empty() {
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
            }
            Some(object @ CaretObject::Image { .. }) => {
                let alt = self.alt.read(cx).value().trim().to_string();
                editor.update(cx, |state, cx| state.replace_object(&object, &image_markdown(&url, &alt, None), cx));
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

    fn open(&mut self, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_string();
        if !url.is_empty() {
            cx.emit(LinkEvent::Open(url.into()));
        }
    }

    /// A web picture: download it into `assets/` and point at the copy.
    fn save_locally(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_string();
        let Some(dir) = self.dir.clone() else { return };
        self.saving = true;
        cx.notify();
        let task = cx.background_spawn(async move { washi_shared::markup::download_picture(&url, &dir.join("assets")) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.saving = false;
                match result {
                    Ok(file) => {
                        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        this.url.update(cx, |u, cx| u.set_value(format!("assets/{name}"), window, cx));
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

    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        cx.emit(LinkEvent::Done);
    }
}

impl Render for LinkSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let label = |text: &'static str| div().pb(px(4.)).text_size(px(13.)).text_color(theme.muted_foreground).child(text);
        let field = |input: &Entity<InputState>| Input::new(input).cleanable(true);
        let mut body = div().px(px(20.)).flex().flex_col().gap(px(12.));
        let buttons = div().px(px(20.)).pt(px(16.)).flex().row_dir().gap(px(10.));
        let apply = ui::wide_button("link-apply", t("inspector.apply"), ButtonKind::Primary, &theme)
            .flex_1()
            .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx)));
        let open = ui::wide_button("link-open", t("inspector.open"), ButtonKind::Plain, &theme)
            .flex_1()
            .on_click(cx.listener(|this, _, _, cx| this.open(cx)));
        let title;
        let buttons = match &self.object {
            Some(CaretObject::Link { .. }) | None => {
                let is_new = self.object.is_none();
                title = if is_new { t("mobile.new_link") } else { t("inspector.link") };
                body = body.child(div().child(label(t("inspector.link"))).child(field(&self.url)));
                buttons
                    .when(!is_new, |d| {
                        d.child(
                            ui::wide_button("link-remove", t("inspector.remove_link"), ButtonKind::Danger, &theme)
                                .flex_1()
                                .on_click(cx.listener(|this, _, window, cx| this.remove_link(window, cx))),
                        )
                        .child(open)
                    })
                    .child(apply)
            }
            _ if self.is_picture() => {
                title = t("inspector.image");
                let current = self.width.clone();
                let web = {
                    let url = self.url.read(cx).value().trim().to_ascii_lowercase();
                    url.starts_with("http://") || url.starts_with("https://")
                };
                let mut sizes = div().flex().row_dir().gap(px(8.));
                for (id, text, value) in [
                    ("size-own", t("inspector.size_original"), None),
                    ("size-25", "25%", Some("25%")),
                    ("size-50", "50%", Some("50%")),
                    ("size-75", "75%", Some("75%")),
                    ("size-100", "100%", Some("100%")),
                ] {
                    let on = current.as_deref() == value;
                    sizes = sizes.child(ui::chip(id, text, on, &theme).on_click(cx.listener(move |this, _, _, cx| {
                        this.width = value.map(str::to_string);
                        cx.notify();
                    })));
                }
                body = body
                    .child(div().child(label(t("inspector.size"))).child(sizes))
                    .child(div().child(label(t("inspector.image"))).child(field(&self.url)))
                    .child(div().child(label(t("inspector.alt"))).child(field(&self.alt)))
                    .children(self.error.clone().map(|e| div().text_size(px(13.)).text_color(theme.danger).child(e)))
                    .when(web, |d| {
                        d.child(
                            ui::chip("link-save-copy", if self.saving { t("inspector.saving") } else { t("inspector.save_copy") }, false, &theme)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if !this.saving {
                                        this.save_locally(window, cx);
                                    }
                                })),
                        )
                    });
                buttons.child(open).child(apply)
            }
            Some(CaretObject::Image { .. }) => {
                title = t("inspector.image");
                buttons.child(apply)
            }
            Some(CaretObject::Atom { .. } | CaretObject::Block { .. }) => {
                title = t("inspector.source");
                body = body.child(
                    div()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme.border)
                        .px(px(8.))
                        .py(px(6.))
                        .font_family(theme.mono_font_family.clone())
                        .child(Textarea::new(&self.source).appearance(false).text_size(px(14.))),
                );
                buttons
                    .child(
                        ui::wide_button("link-cancel", t("inspector.cancel"), ButtonKind::Plain, &theme)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    )
                    .child(apply)
            }
        };
        div().flex().flex_col().child(ui::sheet_title(title)).child(body).child(buttons)
    }
}
