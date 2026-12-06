//! Split view: the open note as the pages of its PDF export, laid out again
//! when the text changes, with Export at hand.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use l10n::{t, tf};

use crate::export::{Format, Job};
use crate::note::Note;

/// How often the text is compared with the pages shown.
const POLL: Duration = Duration::from_millis(700);
/// Pages drawn at most: each is a few megabytes of pixels.
const MAX_PAGES: usize = 12;

pub struct Preview {
    note: Entity<Note>,
    pages: Vec<Arc<RenderImage>>,
    /// Pages of the export not drawn here.
    more: usize,
    /// The Markdown the pages show.
    shown: Option<String>,
    /// Changed text waits one look more, so typing doesn't lay out every word.
    pending: Option<String>,
    busy: bool,
    error: Option<String>,
    /// Width of the pane in pixels at the last render.
    width_px: u32,
    scroll: ScrollHandle,
    _poll: Task<()>,
}

impl Preview {
    pub fn new(note: Entity<Note>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                if this.update_in(cx, |this, window, cx| this.check(window, cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(POLL).await;
            }
        });
        Self {
            note,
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

    /// Show another note (a link was followed, a new note written).
    pub fn set_note(&mut self, note: Entity<Note>, cx: &mut Context<Self>) {
        self.note = note;
        self.shown = None;
        self.pending = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.width_px == 0 {
            return;
        }
        let job = Job::new(&self.note, Format::Pdf, cx);
        let markdown = job.markdown().to_string();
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
        cx.spawn_in(window, async move |this, cx| {
            let result = cx.background_spawn(async move { job.pages(width, MAX_PAGES) }).await;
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

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        // Pages a little sharper than the pane: about half the screen wide.
        let width = (window.viewport_size().width / 2.).max(px(300.));
        let width_px = (f32::from(width) * window.scale_factor()).round().clamp(600., 1400.) as u32;
        if self.width_px != width_px {
            let first = self.width_px == 0;
            self.width_px = width_px;
            if first {
                cx.defer_in(window, |this, window, cx| this.check(window, cx));
            }
        }
        let insets = window.insets();
        let muted = |text: String| div().py(px(40.)).px(px(20.)).text_center().text_size(px(15.)).text_color(theme.muted_foreground).child(text);
        let mut list = div()
            .id("preview-pages")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(theme.muted)
            .px(px(16.))
            .pt(px(16.))
            .pb(insets.safe_area.bottom + px(24.))
            .flex()
            .flex_col()
            .gap(px(16.));
        if let Some(error) = &self.error {
            list = list.child(muted(tf("preview.render_failed", &[("error", error)])));
        } else if self.pages.is_empty() {
            list = list.child(muted(t("mobile.preview_laying_out").to_string()));
        }
        for page in &self.pages {
            // The pane's width, the page's proportions: an image of relative
            // width would otherwise be as many points tall as it has pixels.
            let size = page.size(0);
            let aspect = size.width.0 as f32 / size.height.0.max(1) as f32;
            list = list.child(
                div()
                    .flex_none()
                    .w_full()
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
