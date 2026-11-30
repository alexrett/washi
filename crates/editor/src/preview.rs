//! Fork: rendered previews for Mermaid diagrams and LaTeX math.
//!
//! - A `$$ … $$` math block is an ordinary editable code block whose
//!   language is [`MATH_LANG`]; it serializes back to `$$` fences.
//! - A top-level code block in `mermaid` or [`MATH_LANG`] gets a picture of
//!   its content right below it: an extra render node with no editor key, so
//!   carets, selection and hit-testing never see it.
//! - Inline math `$…$` is an atom drawn as a picture in the line.
//!
//! Pictures come from `note-render` (cached by source) and are turned into
//! GPUI images once per SVG.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gpui::{
    AnyElement, App, Hsla, Image, ImageFormat, ImageSource, IntoElement, ObjectFit, ParentElement,
    Styled, StyledImage, Window, div, img, rems,
};
use gpui_kit::base::text::{
    InlineElement, InlineRenderContext, MarkdownExtensions, MarkdownNode, MarkdownParseContext,
    MarkdownPlugin, editor_host::BlockNode,
};
use markdown::mdast::Node;

/// Code block "language" of a `$$` math block. Never a real fence info
/// string, so a ```` ```math ```` fence keeps its own spelling.
pub const MATH_LANG: &str = "$$";
pub(crate) const MATH_SOURCE: &str = "math-source";
const MATH_INLINE: &str = "math-inline";
const PREVIEW: &str = "diagram-preview";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewKind {
    Mermaid,
    Math,
}

struct PreviewData {
    kind: PreviewKind,
    source: String,
}

/// The preview node to show after a top-level code block, if its language
/// has one.
pub(crate) fn preview_node(lang: Option<&str>, code: &str) -> Option<BlockNode> {
    let kind = match lang? {
        "mermaid" => PreviewKind::Mermaid,
        MATH_LANG => PreviewKind::Math,
        _ => return None,
    };
    if code.trim().is_empty() {
        return None;
    }
    let node = MarkdownNode::new(
        PREVIEW,
        PreviewData {
            kind,
            source: code.to_string(),
        },
    );
    Some(BlockNode::Custom {
        node,
        state: Default::default(),
    })
}

/// Register the math parsers and the preview renderers.
pub(crate) fn extend(extensions: MarkdownExtensions) -> MarkdownExtensions {
    let mut extensions = extensions
        .plugin(MathBlock)
        .plugin(MathInline)
        .plugin(super::html::ImagePlugin)
        .block_renderer(PREVIEW, render_preview);
    for kind in super::alert::KINDS {
        extensions = extensions.block_surface(super::alert::surface_name(kind), move |_, cx| alert_box(kind, cx));
    }
    extensions
}

/// The box of a GitHub alert: GitHub's color for the kind on the left
/// edge and, faintly, behind the text.
fn alert_box(kind: &str, cx: &App) -> gpui::Div {
    let dark = matches!(
        gpui_kit::base::Theme::global(cx).appearance,
        gpui_kit::base::ThemeAppearance::Dark
    );
    let hex = match (kind, dark) {
        ("note", false) => 0x0969da,
        ("note", true) => 0x4493f8,
        ("tip", false) => 0x1a7f37,
        ("tip", true) => 0x3fb950,
        ("important", false) => 0x8250df,
        ("important", true) => 0xab7df8,
        ("warning", false) => 0x9a6700,
        ("warning", true) => 0xd29922,
        (_, false) => 0xcf222e,
        (_, true) => 0xf85149,
    };
    let color: Hsla = gpui::rgb(hex).into();
    div()
        .border_l_4()
        .border_color(color)
        .bg(color.opacity(0.08))
        .rounded_r(rems(0.4))
        .pl(rems(0.9))
        .pr(rems(0.75))
        .py(rems(0.45))
}

/// `$$` blocks arrive as custom nodes holding the formula; the importer
/// turns them into editable [`MATH_LANG`] code blocks.
struct MathBlock;

impl MarkdownPlugin for MathBlock {
    fn is_block(&self) -> bool {
        true
    }
    fn name(&self) -> &str {
        MATH_SOURCE
    }
    fn parse(&self, node: &Node, _cx: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        let Node::Math(math) = node else { return None };
        Some(MarkdownNode::new(MATH_SOURCE, ()).text(math.value.clone()))
    }
}

/// `$…$` stays a verbatim atom (its Markdown is its source) drawn as math.
struct MathInline;

impl MarkdownPlugin for MathInline {
    fn name(&self) -> &str {
        MATH_INLINE
    }
    fn parse(&self, node: &Node, cx: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        let Node::InlineMath(math) = node else { return None };
        let source = cx.node_source(node)?.to_string();
        Some(
            MarkdownNode::new(MATH_INLINE, math.value.clone())
                .text(source.clone())
                .markdown(source),
        )
    }
    fn render_inline(
        &self,
        node: &MarkdownNode,
        context: &InlineRenderContext,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<InlineElement> {
        let tex = node.data::<String>()?;
        let color = css_color(context.text_style().color);
        let result = note_render::math(tex, false, &color);
        let font = context.font_size();
        match result.as_ref() {
            Ok(r) => {
                let image = image_for(&r.svg);
                let element = img(ImageSource::Image(image))
                    .w(font * r.width)
                    .h(font * r.height)
                    .flex_none();
                Some(InlineElement::new(element).with_baseline(font * (r.height - r.depth)))
            }
            // Unparseable math shows as its source text.
            Err(_) => Some(InlineElement::new(node.as_text().to_string())),
        }
    }
}

fn render_preview(node: &MarkdownNode, _window: &mut Window, cx: &mut App) -> AnyElement {
    let Some(data) = node.data::<PreviewData>() else {
        return div().into_any_element();
    };
    let theme = gpui_kit::base::Theme::global(cx);
    let colors = &theme.tokens.colors;
    let dark = matches!(theme.appearance, gpui_kit::base::ThemeAppearance::Dark);
    let result = match data.kind {
        PreviewKind::Mermaid => note_render::mermaid(&data.source, dark),
        PreviewKind::Math => note_render::math(&data.source, true, &css_color(colors.foreground)),
    };
    let frame = div().w_full().flex().justify_center().pb(rems(0.75));
    match result.as_ref() {
        Ok(r) => {
            let image = image_for(&r.svg);
            // Diagram sizes are CSS pixels at 100 % zoom; math sizes are em.
            let (w, h) = match data.kind {
                PreviewKind::Mermaid => (rems(r.width / 16.), rems(r.height / 16.)),
                PreviewKind::Math => (rems(r.width * 1.2), rems(r.height * 1.2)),
            };
            frame
                .child(
                    img(ImageSource::Image(image))
                        .w(w)
                        .h(h)
                        .max_w_full()
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        }
        Err(e) => frame
            .child(
                div()
                    .text_xs()
                    .text_color(colors.muted_foreground)
                    .child(l10n::tf("preview.render_failed", &[("error", &e)])),
            )
            .into_any_element(),
    }
}

/// One GPUI image per distinct SVG, so frames reuse the rasterized texture.
fn image_for(svg: &Arc<str>) -> Arc<Image> {
    thread_local! {
        static IMAGES: RefCell<HashMap<u64, Arc<Image>>> = RefCell::default();
    }
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    let key = hasher.finish();
    IMAGES.with(|images| {
        let mut images = images.borrow_mut();
        if images.len() > 512 {
            images.clear();
        }
        images
            .entry(key)
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Svg, svg.as_bytes().to_vec())))
            .clone()
    })
}

fn css_color(color: Hsla) -> String {
    let rgba = color.to_rgb();
    format!(
        "#{:02x}{:02x}{:02x}",
        (rgba.r * 255.).round() as u8,
        (rgba.g * 255.).round() as u8,
        (rgba.b * 255.).round() as u8
    )
}
