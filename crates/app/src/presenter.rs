//! The active document shown as slides, full screen (⌥⌘P).
//!
//! Arrows, space, Page Up/Down and clicks move between slides, N shows the
//! speaker notes, Esc ends the show. Slides are rasterized off the main
//! thread at the screen's resolution, the current one and its neighbours;
//! the rest are released.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use l10n::{t, tf};
use note_export::slides::Deck;

/// Slides kept rasterized behind and ahead of the current one.
const BEHIND: usize = 1;
const AHEAD: usize = 2;

pub struct Presenter {
    deck: Arc<Deck>,
    index: usize,
    images: HashMap<usize, Arc<RenderImage>>,
    rendering: HashSet<usize>,
    /// Width in device pixels the images are rendered at.
    width_px: u32,
    /// Bumped when the width changes, so late renders are dropped.
    generation: u64,
    /// The last image shown, kept on screen while the next one renders.
    shown: Option<Arc<RenderImage>>,
    notes: bool,
    hint: bool,
    focus: FocusHandle,
}

impl Presenter {
    /// Open the show full screen on `display` (the editor's).
    pub fn open(deck: Deck, display: Option<Rc<dyn PlatformDisplay>>, cx: &mut App) {
        let bounds = display
            .as_ref()
            .map(|d| d.bounds())
            .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1280.), px(800.))));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Fullscreen(bounds)),
            titlebar: None,
            display_id: display.map(|d| d.id()),
            focus: true,
            show: true,
            ..Default::default()
        };
        let opened = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                // The keys, for a few seconds.
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(4)).await;
                    let _ = this.update(cx, |this: &mut Presenter, cx| {
                        this.hint = false;
                        cx.notify();
                    });
                })
                .detach();
                Presenter {
                    deck: Arc::new(deck),
                    index: 0,
                    images: HashMap::new(),
                    rendering: HashSet::new(),
                    width_px: 0,
                    generation: 0,
                    shown: None,
                    notes: false,
                    hint: true,
                    focus,
                }
            })
        });
        if let Err(e) = opened {
            eprintln!("washi: cannot open the slide show: {e}");
        }
    }

    fn go(&mut self, index: usize, cx: &mut Context<Self>) {
        let index = index.min(self.deck.len().saturating_sub(1));
        if index != self.index {
            self.index = index;
            cx.notify();
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.platform || keystroke.modifiers.control {
            return;
        }
        self.hint = false;
        let last = self.deck.len().saturating_sub(1);
        match keystroke.key.as_str() {
            "right" | "down" | "space" | "pagedown" | "enter" => self.go(self.index + 1, cx),
            "left" | "up" | "backspace" | "pageup" => self.go(self.index.saturating_sub(1), cx),
            "home" => self.go(0, cx),
            "end" => self.go(last, cx),
            "escape" => {
                window.remove_window();
                return;
            }
            // N, also on a Cyrillic layout.
            "n" | "т" => self.notes = !self.notes,
            _ => return,
        }
        cx.notify();
        cx.stop_propagation();
    }

    /// Rasterize what is about to be shown; release what is far away.
    fn prepare(&mut self, width_px: u32, window: &mut Window, cx: &mut Context<Self>) {
        if width_px.abs_diff(self.width_px) > 2 {
            self.width_px = width_px;
            self.generation += 1;
            self.rendering.clear();
            for (_, image) in self.images.drain() {
                let _ = window.drop_image(image);
            }
        }
        let far: Vec<usize> = self
            .images
            .keys()
            .copied()
            .filter(|&i| i + BEHIND + 1 < self.index || i > self.index + AHEAD + 1)
            .collect();
        for i in far {
            if let Some(image) = self.images.remove(&i) {
                let _ = window.drop_image(image);
            }
        }
        let wanted = self.index.saturating_sub(BEHIND)..=(self.index + AHEAD).min(self.deck.len().saturating_sub(1));
        // The current slide first.
        let order = std::iter::once(self.index).chain(wanted.filter(|&i| i != self.index));
        for i in order {
            if i >= self.deck.len() || self.images.contains_key(&i) || !self.rendering.insert(i) {
                continue;
            }
            let deck = self.deck.clone();
            let generation = self.generation;
            let width = self.width_px;
            cx.spawn_in(window, async move |this, cx| {
                let image = cx
                    .background_spawn(async move { deck.render(i, width).map(render_image) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.generation != generation {
                        return;
                    }
                    this.rendering.remove(&i);
                    if let Some(image) = image {
                        this.images.insert(i, Arc::new(image));
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    fn overlay(&self, text: String) -> Div {
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .px(px(32.))
            .py(px(20.))
            .bg(hsla(0., 0., 0., 0.78))
            .text_color(hsla(0., 0., 1., 0.92))
            .text_size(px(20.))
            .line_height(px(28.))
            .child(text)
    }
}

/// GPUI wants BGRA.
fn render_image(mut rgba: image::RgbaImage) -> RenderImage {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    RenderImage::new(vec![image::Frame::new(rgba)])
}

impl Render for Presenter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
        let aspect = self.deck.aspect();
        let (w, h) = if vw / vh.max(1.) > aspect { (vh * aspect, vh) } else { (vw, vw / aspect) };
        self.prepare((w * window.scale_factor()).round() as u32, window, cx);
        if let Some(image) = self.images.get(&self.index) {
            self.shown = Some(image.clone());
        }

        let total = self.deck.len();
        let counter = tf("present.counter", &[("n", &(self.index + 1)), ("total", &total)]);
        let notes = self.deck.notes.get(self.index).filter(|n| !n.trim().is_empty());
        div()
            .id("slides")
            .key_context("Presenter")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_click(cx.listener(|this, _, _, cx| {
                this.hint = false;
                this.go(this.index + 1, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| this.go(this.index.saturating_sub(1), cx)),
            )
            .size_full()
            .bg(gpui_kit::black())
            .flex()
            .items_center()
            .justify_center()
            .when_some(self.shown.clone(), |d, image| {
                d.child(img(ImageSource::Render(image)).w(px(w)).h(px(h)))
            })
            .when(self.notes, |d| {
                let text = match notes {
                    Some(notes) => format!("{counter}\n\n{notes}"),
                    None => format!("{counter} · {}", t("present.no_notes")),
                };
                d.child(self.overlay(text))
            })
            .when(self.hint && !self.notes, |d| d.child(self.overlay(t("present.hint").to_string())))
    }
}

impl Focusable for Presenter {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Ready-made slides to start from: a whole deck (File → New Presentation)
/// and single layouts (Format → Slide), in the UI language.
pub mod snippets {
    use l10n::t;

    #[derive(Clone, Copy, Debug)]
    pub enum Layout {
        Title,
        Bullets,
        Columns,
        PictureLeft,
        PictureRight,
        Section,
        Notes,
    }

    fn bullets() -> String {
        format!(
            "- {}\n- {}\n- {}\n",
            t("present.snippet.point1"),
            t("present.snippet.point2"),
            t("present.snippet.point3")
        )
    }

    fn columns() -> String {
        format!(
            "<!-- _class: columns -->\n\n## {}\n\n### {}\n\n- {}\n- {}\n\n### {}\n\n- {}\n- {}\n",
            t("present.snippet.comparison"),
            t("present.snippet.left"),
            t("present.snippet.point1"),
            t("present.snippet.point2"),
            t("present.snippet.right"),
            t("present.snippet.point1"),
            t("present.snippet.point2"),
        )
    }

    fn picture(side: &str) -> String {
        format!(
            "![bg {side}:40%](picture.jpg)\n\n## {}\n\n{}\n",
            t("present.snippet.slide_title"),
            t("present.snippet.picture_text")
        )
    }

    impl Layout {
        /// The slide's Markdown, starting with its rule (notes: just the
        /// comment). The rule is `***`: pasted text that starts with `---`
        /// reads as front matter. The editor saves it as `---`.
        pub fn markdown(self) -> String {
            match self {
                Layout::Notes => self.body(),
                _ => format!("***\n\n{}", self.body()),
            }
        }

        /// The slide without its rule.
        fn body(self) -> String {
            match self {
                Layout::Title => format!(
                    "<!-- _class: lead -->\n\n# {}\n\n{}\n",
                    t("present.snippet.title"),
                    t("present.snippet.subtitle")
                ),
                Layout::Bullets => format!("## {}\n\n{}", t("present.snippet.slide_title"), bullets()),
                Layout::Columns => columns(),
                Layout::PictureLeft => picture("left"),
                Layout::PictureRight => picture("right"),
                Layout::Section => format!("<!-- _class: lead invert -->\n\n## {}\n", t("present.snippet.section")),
                Layout::Notes => format!("<!-- {} -->\n", t("present.snippet.notes")),
            }
        }
    }

    /// A short deck showing every layout.
    pub fn deck() -> String {
        format!(
            "---\nmarp: true\n---\n\n<!-- _class: lead -->\n\n# {title}\n\n{subtitle}\n\n---\n\n## {slide}\n\n{bullets}\n<!-- {notes} -->\n\n---\n\n{columns}\n---\n\n{section}\n---\n\n{picture}\n---\n\n<!-- _class: lead -->\n\n## {thanks}\n",
            title = t("present.snippet.title"),
            subtitle = t("present.snippet.subtitle"),
            slide = t("present.snippet.slide_title"),
            bullets = bullets(),
            notes = t("present.snippet.notes"),
            columns = columns(),
            section = Layout::Section.body(),
            picture = Layout::PictureRight.body(),
            thanks = t("present.snippet.thanks"),
        )
    }
}
