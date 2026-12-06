//! Split view: the active tab as the pages of its PDF export, laid out
//! again when the text changes.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use l10n::{t, tf};

use crate::document::Document;

/// How often the text is compared with the pages shown.
const POLL: Duration = Duration::from_millis(700);
/// Pages drawn at most: each is a few megabytes of pixels.
const MAX_PAGES: usize = 12;

pub struct Preview {
    doc: Entity<Document>,
    pages: Vec<Arc<RenderImage>>,
    /// Pages of the export not drawn here.
    more: usize,
    /// The Markdown the pages show.
    shown: Option<String>,
    /// Changed text waits one look more, so typing doesn't lay out every word.
    pending: Option<String>,
    busy: bool,
    error: Option<String>,
    /// Width of the pages in pixels at the last render.
    width_px: u32,
    scroll: ScrollHandle,
    _poll: Task<()>,
}

impl Preview {
    pub fn new(doc: Entity<Document>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                if this.update_in(cx, |this, window, cx| this.check(window, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(POLL).await;
            }
        });
        Self {
            doc,
            pages: Vec::new(),
            more: 0,
            shown: None,
            pending: None,
            busy: false,
            error: None,
            width_px: 0,
            scroll: ScrollHandle::new(),
            _poll: poll,
        }
    }

    /// Show another tab (the active one changed).
    pub fn set_doc(&mut self, doc: Entity<Document>, cx: &mut Context<Self>) {
        if self.doc == doc {
            return;
        }
        self.doc = doc;
        self.shown = None;
        self.pending = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.width_px == 0 {
            return;
        }
        let (markdown, options) = crate::workspace::export_input(self.doc.read(cx), cx);
        if self.shown.as_ref() == Some(&markdown) {
            self.pending = None;
            return;
        }
        // The first look lays out at once; later changes wait for a pause.
        if self.shown.is_some() && self.pending.as_ref() != Some(&markdown) {
            self.pending = Some(markdown);
            return;
        }
        self.pending = None;
        self.busy = true;
        let width = self.width_px;
        let source = markdown.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = cx.background_spawn(async move { pages(&source, &options, width) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.busy = false;
                this.shown = Some(markdown);
                match result {
                    Ok((pages, total)) => {
                        for old in std::mem::replace(&mut this.pages, pages) {
                            let _ = window.drop_image(old);
                        }
                        this.more = total.saturating_sub(this.pages.len());
                        this.error = None;
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Give the pages back to the GPU when the pane closes.
    pub fn release(&mut self, window: &mut Window) {
        for page in self.pages.drain(..) {
            let _ = window.drop_image(page);
        }
    }
}

/// The export's first pages as GPUI images, `width_px` wide, and how many
/// pages there are in all.
fn pages(markdown: &str, options: &note_export::Options, width_px: u32) -> Result<(Vec<Arc<RenderImage>>, usize), String> {
    let pages = note_export::pdf::layout(markdown, options)?;
    let images = (0..pages.len().min(MAX_PAGES))
        .filter_map(|i| pages.render(i, width_px))
        .map(|mut rgba| {
            // GPUI wants BGRA.
            for pixel in rgba.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]))
        })
        .collect();
    Ok((images, pages.len()))
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        // Pages a little sharper than the pane: about half the window wide.
        let width = (window.viewport_size().width / 2.).max(px(300.));
        let width_px = (f32::from(width) * window.scale_factor()).round().clamp(600., 1600.) as u32;
        if self.width_px != width_px {
            let first = self.width_px == 0;
            self.width_px = width_px;
            if first {
                cx.defer_in(window, |this, window, cx| this.check(window, cx));
            }
        }
        let muted = |text: String| {
            div().py(px(40.)).px(px(20.)).text_center().text_size(px(13.)).text_color(theme.muted_foreground).child(text)
        };
        let mut list = div()
            .id("preview-pages")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(theme.muted)
            .p(px(20.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(20.));
        if let Some(error) = &self.error {
            list = list.child(muted(tf("preview.render_failed", &[("error", error)])));
        } else if self.pages.is_empty() {
            list = list.child(muted(t("mobile.preview_laying_out").to_string()));
        }
        for page in &self.pages {
            // The pane's width, the page's proportions.
            let size = page.size(0);
            let aspect = size.width.0 as f32 / size.height.0.max(1) as f32;
            list = list.child(
                div()
                    .flex_none()
                    .w_full()
                    .max_w(px(820.))
                    .aspect_ratio(aspect)
                    .bg(white())
                    .shadow_md()
                    .child(img(page.clone()).size_full()),
            );
        }
        if self.more > 0 {
            let total = self.pages.len() + self.more;
            list = list.child(muted(tf("mobile.preview_shown", &[("shown", &self.pages.len()), ("count", &total)])));
        }
        list
    }
}
