//! Fork: HTML in a document drawn rather than shown as source, the subset
//! READMEs use: `<p align="center">`, `<img width>`, tables, lists,
//! `<details>`, headings, `<kbd>`, `<b>`, links, and comments (faint, so a
//! deck's directives stay in sight).
//!
//! HTML blocks and inline tags are atoms of the editor (`import.rs`): they
//! are selected and deleted whole, and edited in source mode. Inline tags
//! stay visible but faint, and style the text between them (`direct.rs`).

use std::cell::RefCell;

use gpui::{
    AnyElement, App, FontStyle, FontWeight, HighlightStyle, Hsla, ImageSource, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement, SharedString, SharedUri, StrikethroughStyle, Styled,
    StyledImage, StyledText, UnderlineStyle, Window, div, img, px, relative, rems,
};
use gpui_kit::base::text::{InlineElement, InlineRenderContext, MarkdownNode};
use gpui_kit::prelude::FluentBuilder as _;
use note_core::html::{self, Element, Node};

use crate::element::ImageResolver;

thread_local! {
    /// How the editor being drawn finds images (relative to its file).
    static IMAGES: RefCell<Option<ImageResolver>> = const { RefCell::new(None) };
    /// Its text column's width in the last frame: pictures never exceed it.
    static COLUMN: std::cell::Cell<Option<gpui::Pixels>> = const { std::cell::Cell::new(None) };
}

/// Called by the editor before it draws its blocks.
pub(crate) fn set_image_resolver(resolver: Option<ImageResolver>, column: Option<gpui::Pixels>) {
    IMAGES.with(|images| *images.borrow_mut() = resolver);
    COLUMN.with(|c| c.set(column));
}

fn image_source(src: &str) -> Option<ImageSource> {
    let uri = SharedUri::from(src.to_string());
    IMAGES.with(|images| images.borrow().as_ref().map(|resolve| resolve(&uri)))
}

/// Name of the inline node a Markdown image that can't be shown is drawn
/// as (`direct.rs`); the shared renderer draws the others.
pub(crate) const IMAGE: &str = "editor-image";

/// Where a picture stands with GPUI's image cache.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Load {
    Pending,
    Ready,
    Failed,
}

static LOADS: std::sync::Mutex<Option<std::collections::HashMap<String, Load>>> = std::sync::Mutex::new(None);

fn source_key(source: &ImageSource) -> Option<String> {
    match source {
        ImageSource::Resource(gpui::Resource::Path(path)) => Some(path.display().to_string()),
        ImageSource::Resource(gpui::Resource::Uri(uri)) => Some(uri.to_string()),
        _ => None,
    }
}

/// How the picture at `url` (as the document writes it) stands: a missing
/// file fails at once, a web picture once GPUI gave up on it.
pub(crate) fn load_state(url: &str) -> Load {
    let Some(source) = image_source(url) else { return Load::Ready };
    if let ImageSource::Resource(gpui::Resource::Path(path)) = &source
        && !path.exists()
    {
        return Load::Failed;
    }
    let Some(key) = source_key(&source) else { return Load::Ready };
    LOADS
        .lock()
        .ok()
        .and_then(|loads| loads.as_ref().and_then(|l| l.get(&key).copied()))
        .unwrap_or(Load::Pending)
}

/// Ask GPUI's image cache about every picture in `urls` (which starts the
/// loads); `true` when one of them changed state since the last time, so
/// the projection must be redone.
pub(crate) fn poll_images(urls: &[String], window: &mut Window, cx: &mut App) -> bool {
    let mut changed = false;
    for url in urls {
        let Some(source) = image_source(url) else { continue };
        let Some(key) = source_key(&source) else { continue };
        let ImageSource::Resource(resource) = &source else { continue };
        let state = match window.use_asset::<gpui::ImgResourceLoader>(resource, cx) {
            None => Load::Pending,
            Some(Ok(_)) => Load::Ready,
            Some(Err(_)) => Load::Failed,
        };
        if let Ok(mut loads) = LOADS.lock() {
            let loads = loads.get_or_insert_with(Default::default);
            if loads.insert(key, state) != Some(state) {
                changed = true;
            }
        }
    }
    changed
}

/// The stand-in for a Markdown image that can't be shown. Its text is the
/// atom character, so caret offsets stay the model's.
pub(crate) fn unavailable_node(image: &gpui_kit::base::text::editor_host::ImageNode) -> gpui_kit::base::text::editor_host::InlineNode {
    let label: SharedString = image.alt.clone().filter(|a| !a.is_empty()).unwrap_or_else(|| image.url.to_string().into());
    gpui_kit::base::text::editor_host::InlineNode::custom(
        MarkdownNode::new(IMAGE, image.clone())
            .text(crate::inline::ATOM_CHAR.to_string())
            .accessibility_label(label),
    )
}

/// Registers the drawing of [`unavailable_node`]s; parses nothing.
pub(crate) struct ImagePlugin;

impl gpui_kit::base::text::MarkdownPlugin for ImagePlugin {
    fn name(&self) -> &str {
        IMAGE
    }
    fn parse(&self, _: &markdown::mdast::Node, _: &gpui_kit::base::text::MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        None
    }
    fn render_inline(&self, node: &MarkdownNode, context: &InlineRenderContext, _: &mut Window, cx: &mut App) -> Option<InlineElement> {
        let image = node.data::<gpui_kit::base::text::editor_host::ImageNode>()?;
        let palette = Palette::new(cx);
        let alt = image.alt.as_ref().filter(|a| !a.is_empty()).map(|a| a.to_string());
        Some(InlineElement::new(unavailable(&palette, alt.as_deref(), &image.url, context.font_size())))
    }
}

/// Inline HTML `<img>` atoms carry their load state in their drawn text,
/// so the line is measured again when it changes (`direct.rs`).
pub(crate) fn inline_img_text(source: &str) -> Option<String> {
    let (tag, closing) = html::parse_tag(source)?;
    if closing || tag.tag != "img" {
        return None;
    }
    let src = tag.attr("src")?;
    Some(match load_state(src) {
        Load::Pending => source.to_string(),
        Load::Ready => format!("{source}\u{200b}"),
        Load::Failed => format!("{source}\u{200c}"),
    })
}

/// The pictures a document shows, as it writes them: Markdown images and
/// inline HTML `<img>`s.
pub(crate) fn image_urls(doc: &crate::document::EditorDocument) -> Vec<String> {
    let mut out = Vec::new();
    for leaf in doc.leaves() {
        let Some(inline) = doc.inline(*leaf) else { continue };
        for (_, _, atom) in inline.pieces() {
            match atom {
                Some(crate::inline::InlineAtom::Image(image)) => out.push(image.url.to_string()),
                Some(crate::inline::InlineAtom::Custom(node)) => {
                    if let Some((tag, false)) = html::parse_tag(node.as_text())
                        && tag.tag == "img"
                        && let Some(src) = tag.attr("src")
                    {
                        out.push(src.to_string());
                    }
                }
                None => {}
            }
        }
    }
    out
}

/// What stands in for a picture that isn't there or didn't load: a framed
/// line with its alt text (or file name).
fn unavailable(palette: &Palette, alt: Option<&str>, src: &str, font_size: gpui::Pixels) -> AnyElement {
    let name = src.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(src);
    let text = match alt {
        Some(alt) if alt != name => format!("{alt} · {name}"),
        _ => name.to_string(),
    };
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .px(px(8.))
        .py(px(3.))
        .rounded(px(5.))
        .border_1()
        .border_color(palette.border)
        .bg(palette.code.opacity(0.5))
        .text_color(palette.muted)
        .text_size(font_size * 0.85)
        .child("🖼")
        .child(l10n::tf("image.unavailable", &[("name", &text)]))
        .into_any_element()
}

#[derive(Clone, Copy)]
struct Palette {
    muted: Hsla,
    border: Hsla,
    link: Hsla,
    code: Hsla,
    mark: Hsla,
}

impl Palette {
    fn new(cx: &App) -> Self {
        let theme = gpui_kit::base::Theme::global(cx);
        let colors = &theme.tokens.colors;
        let dark = matches!(theme.appearance, gpui_kit::base::ThemeAppearance::Dark);
        Self {
            muted: colors.muted_foreground,
            border: colors.border,
            link: if dark { gpui::rgb(0x4493f8).into() } else { gpui::rgb(0x0969da).into() },
            code: colors.foreground.opacity(0.14),
            mark: gpui::rgba(0xffe066aa).into(),
        }
    }
}

/// Text styling inherited down the tree.
#[derive(Clone, Copy, Default)]
struct Look {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    code: bool,
    link: bool,
    mark: bool,
    faint: bool,
}

impl Look {
    fn with_tag(mut self, e: &Element) -> Self {
        match e.tag.as_str() {
            "b" | "strong" | "th" | "summary" | "dt" => self.bold = true,
            "i" | "em" | "cite" | "var" | "dfn" => self.italic = true,
            "u" | "ins" => self.underline = true,
            "s" | "del" | "strike" => self.strike = true,
            "code" | "kbd" | "samp" | "tt" => self.code = true,
            "a" if e.attr("href").is_some() => self.link = true,
            "mark" => self.mark = true,
            "small" | "sub" | "sup" | "figcaption" | "caption" => self.faint = true,
            tag if tag.len() == 2 && tag.starts_with('h') => self.bold = true,
            _ => {}
        }
        self
    }

    fn highlight(self, palette: &Palette) -> HighlightStyle {
        HighlightStyle {
            font_weight: self.bold.then_some(FontWeight::BOLD),
            font_style: self.italic.then_some(FontStyle::Italic),
            underline: (self.underline || self.link).then_some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            }),
            strikethrough: self.strike.then_some(StrikethroughStyle { thickness: px(1.), color: None }),
            background_color: if self.mark {
                Some(palette.mark)
            } else if self.code {
                Some(palette.code)
            } else {
                None
            },
            color: if self.link {
                Some(palette.link)
            } else if self.faint {
                Some(palette.muted)
            } else {
                None
            },
            ..Default::default()
        }
    }
}

/// A block atom: HTML drawn; front matter and footnote definitions as
/// their source, faint.
pub(crate) fn render_block(node: &MarkdownNode, _window: &mut Window, cx: &mut App) -> AnyElement {
    let source = node.as_text();
    let palette = Palette::new(cx);
    if !source.trim_start().starts_with('<') {
        return div().w_full().text_color(palette.muted).child(source.to_string()).into_any_element();
    }
    let nodes = html::parse(source);
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(rems(0.5))
        .children(blocks(&nodes, &palette, Look::default(), None))
        .into_any_element()
}

/// An inline atom: an `<img>` as the picture; other tags and comments faint
/// and small (the text between paired tags is styled in `direct.rs`).
/// `None` (footnote references) keeps the default drawing.
pub(crate) fn render_inline(
    node: &MarkdownNode,
    context: &InlineRenderContext,
    cx: &mut App,
) -> Option<InlineElement> {
    let source = node.as_text().trim();
    if !source.starts_with('<') {
        return None;
    }
    let palette = Palette::new(cx);
    if let Some((tag, false)) = html::parse_tag(source)
        && tag.tag == "img"
        && let Some(picture) = image(&tag, &palette, Some(context.font_size()))
    {
        return Some(InlineElement::new(picture));
    }
    Some(InlineElement::new(
        div()
            .text_color(palette.muted.opacity(0.7))
            .text_size(context.font_size() * 0.72)
            .child(source.to_string()),
    ))
}

/// What an `<a>` / `<kbd>` / … tag atom does to the text after it, for
/// `direct.rs`: `Some((tag, opens))` for the paired formatting tags.
pub fn formatting_tag(source: &str) -> Option<(String, bool, Option<String>)> {
    let (element, closing) = html::parse_tag(source)?;
    let known = matches!(
        element.tag.as_str(),
        "b" | "strong" | "i" | "em" | "kbd" | "code" | "samp" | "tt" | "a" | "ins" | "cite" | "var"
    );
    known.then(|| {
        let href = element.attr("href").map(str::to_string);
        (element.tag, !closing, href)
    })
}

/// Block-level layout of `nodes`: runs of inline content become wrapped
/// lines, block elements their own boxes.
fn blocks(nodes: &[Node], palette: &Palette, look: Look, align: Option<&'static str>) -> Vec<AnyElement> {
    let mut out = Vec::new();
    let mut run: Vec<&Node> = Vec::new();
    let flush = |run: &mut Vec<&Node>, out: &mut Vec<AnyElement>| {
        if let Some(line) = inline_run(run, palette, look, align) {
            out.push(line);
        }
        run.clear();
    };
    for node in nodes {
        match node {
            Node::Element(e) if html::is_block(&e.tag) => {
                flush(&mut run, &mut out);
                out.push(block(e, palette, look, align));
            }
            Node::Comment(text) => {
                flush(&mut run, &mut out);
                out.push(
                    div()
                        .text_color(palette.muted.opacity(0.7))
                        .text_size(rems(0.75))
                        .child(format!("<!-- {text} -->"))
                        .into_any_element(),
                );
            }
            other => run.push(other),
        }
    }
    flush(&mut run, &mut out);
    out
}

fn block(e: &Element, palette: &Palette, look: Look, align: Option<&'static str>) -> AnyElement {
    let align = e.align().or(align);
    let look = look.with_tag(e);
    let column = || {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(rems(0.4))
            .when(align == Some("center"), |d| d.items_center())
            .when(align == Some("right"), |d| d.items_end())
    };
    match e.tag.as_str() {
        "hr" => div().w_full().h(px(1.)).bg(palette.border).my(rems(0.5)).into_any_element(),
        heading @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
            let size = match heading {
                "h1" => 1.75,
                "h2" => 1.45,
                "h3" => 1.2,
                _ => 1.05,
            };
            column().text_size(rems(size)).children(blocks(&e.children, palette, look, align)).into_any_element()
        }
        "ul" | "ol" => {
            let ordered = e.tag == "ol";
            let start: usize = e.attr("start").and_then(|s| s.parse().ok()).unwrap_or(1);
            let items = e.children.iter().filter_map(|n| match n {
                Node::Element(li) if li.tag == "li" => Some(li),
                _ => None,
            });
            column()
                .gap(rems(0.2))
                .children(items.enumerate().map(|(i, li)| {
                    let marker = if ordered { format!("{}.", start + i) } else { "•".into() };
                    div()
                        .flex()
                        .flex_row()
                        .gap(rems(0.5))
                        .child(div().flex_none().text_color(palette.muted).child(marker))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(rems(0.3))
                                .children(blocks(&li.children, palette, look, None)),
                        )
                }))
                .into_any_element()
        }
        "table" => table(e, palette, look),
        "details" => {
            let summary = e.children.iter().find_map(|n| match n {
                Node::Element(s) if s.tag == "summary" => Some(s),
                _ => None,
            });
            let rest: Vec<Node> = e
                .children
                .iter()
                .filter(|n| !matches!(n, Node::Element(s) if s.tag == "summary"))
                .cloned()
                .collect();
            let title = summary.map(|s| s.children.clone()).unwrap_or_else(|| vec![Node::Text("Details".into())]);
            column()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(rems(0.4))
                        .child(div().text_color(palette.muted).child("▾"))
                        .children(blocks(&title, palette, look.with_tag(&Element { tag: "summary".into(), ..Default::default() }), None)),
                )
                .child(div().pl(rems(1.1)).flex().flex_col().gap(rems(0.4)).children(blocks(&rest, palette, look, None)))
                .into_any_element()
        }
        "blockquote" => div()
            .w_full()
            .border_l_2()
            .border_color(palette.border)
            .pl(rems(0.8))
            .text_color(palette.muted)
            .flex()
            .flex_col()
            .gap(rems(0.4))
            .children(blocks(&e.children, palette, look, align))
            .into_any_element(),
        "pre" => div()
            .w_full()
            .bg(palette.code)
            .rounded(rems(0.3))
            .p(rems(0.6))
            .font_family("Menlo")
            .text_size(rems(0.85))
            .child(raw_text(&e.children).trim_matches('\n').to_string())
            .into_any_element(),
        "script" | "style" | "head" | "title" | "template" => div().into_any_element(),
        _ => column().children(blocks(&e.children, palette, look, align)).into_any_element(),
    }
}

fn table(e: &Element, palette: &Palette, look: Look) -> AnyElement {
    fn rows<'a>(nodes: &'a [Node], out: &mut Vec<&'a Element>) {
        for node in nodes {
            if let Node::Element(e) = node {
                match e.tag.as_str() {
                    "tr" => out.push(e),
                    "thead" | "tbody" | "tfoot" => rows(&e.children, out),
                    _ => {}
                }
            }
        }
    }
    let mut list = Vec::new();
    rows(&e.children, &mut list);
    let count = list.len();
    div()
        .max_w_full()
        .border_1()
        .border_color(palette.border)
        .rounded(rems(0.25))
        .flex()
        .flex_col()
        .children(list.into_iter().enumerate().map(|(r, row)| {
            let cells: Vec<&Element> = row
                .children
                .iter()
                .filter_map(|n| match n {
                    Node::Element(c) if c.tag == "td" || c.tag == "th" => Some(c),
                    _ => None,
                })
                .collect();
            let last = cells.len().saturating_sub(1);
            div()
                .flex()
                .flex_row()
                .when(r + 1 < count, |d| d.border_b_1().border_color(palette.border))
                .children(cells.into_iter().enumerate().map(move |(c, cell)| {
                    let span: usize = cell.attr("colspan").and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
                    div()
                        .flex_grow(span as f32)
                        .flex_basis(relative(0.))
                        .min_w(rems(3.))
                        .px(rems(0.6))
                        .py(rems(0.3))
                        .when(c < last, |d| d.border_r_1().border_color(palette.border))
                        .flex()
                        .flex_col()
                        .gap(rems(0.3))
                        .children(blocks(&cell.children, palette, look.with_tag(cell), cell.align()))
                }))
        }))
        .into_any_element()
}

/// One piece of a line of inline content.
enum Piece {
    Text { text: String, runs: Vec<(std::ops::Range<usize>, HighlightStyle)> },
    Picture(AnyElement),
    Break,
}

/// Inline content as lines: text wraps; pictures (badges, logos) sit in the
/// flow; `<br>` breaks the line. `None` when there's nothing to show.
fn inline_run(nodes: &[&Node], palette: &Palette, look: Look, align: Option<&'static str>) -> Option<AnyElement> {
    let mut pieces: Vec<Piece> = Vec::new();
    for node in nodes {
        inline(node, palette, look, &mut pieces);
    }
    // Trim the white space around the run.
    if let Some(Piece::Text { text, runs }) = pieces.first_mut() {
        let trimmed = text.trim_start().to_string();
        let cut = text.len() - trimmed.len();
        *runs = shift(runs, cut);
        *text = trimmed;
    }
    if let Some(Piece::Text { text, .. }) = pieces.last_mut() {
        let len = text.trim_end().len();
        text.truncate(len);
    }
    pieces.retain(|p| !matches!(p, Piece::Text { text, .. } if text.trim().is_empty()));
    while matches!(pieces.last(), Some(Piece::Break)) {
        pieces.pop();
    }
    if pieces.is_empty() {
        return None;
    }
    let only_text = pieces.iter().all(|p| matches!(p, Piece::Text { .. } | Piece::Break));
    let text_element = |text: String, runs: Vec<(std::ops::Range<usize>, HighlightStyle)>| {
        StyledText::new(SharedString::from(text)).with_highlights(runs)
    };
    if only_text {
        // Lines of wrapping text.
        let mut column = div()
            .w_full()
            .flex()
            .flex_col()
            .when(align == Some("center"), |d| d.text_center())
            .when(align == Some("right"), |d| d.text_right());
        for piece in pieces {
            if let Piece::Text { text, runs } = piece {
                column = column.child(text_element(text, runs));
            }
        }
        return Some(column.into_any_element());
    }
    let mut row = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(rems(0.25))
        .when(align == Some("center"), |d| d.justify_center())
        .when(align == Some("right"), |d| d.justify_end());
    for piece in pieces {
        row = match piece {
            Piece::Text { text, runs } => row.child(div().max_w_full().child(text_element(text, runs))),
            Piece::Picture(picture) => row.child(picture),
            Piece::Break => row.child(div().w_full().h(px(0.))),
        };
    }
    Some(row.id("html-line").into_any_element())
}

fn shift(runs: &[(std::ops::Range<usize>, HighlightStyle)], cut: usize) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    runs.iter()
        .filter(|(r, _)| r.end > cut)
        .map(|(r, s)| (r.start.saturating_sub(cut)..r.end - cut, *s))
        .collect()
}

fn inline(node: &Node, palette: &Palette, look: Look, pieces: &mut Vec<Piece>) {
    match node {
        Node::Text(text) => {
            let text = html::collapse_spaces(text);
            if !matches!(pieces.last(), Some(Piece::Text { .. })) {
                pieces.push(Piece::Text { text: String::new(), runs: Vec::new() });
            }
            if let Some(Piece::Text { text: buffer, runs }) = pieces.last_mut() {
                // One space between pieces, not two.
                let text = if buffer.ends_with(' ') { text.trim_start().to_string() } else { text };
                let start = buffer.len();
                buffer.push_str(&text);
                let style = look.highlight(palette);
                if style != HighlightStyle::default() && !text.is_empty() {
                    runs.push((start..buffer.len(), style));
                }
            }
        }
        Node::Comment(_) => {}
        Node::Element(e) => match e.tag.as_str() {
            "br" => pieces.push(Piece::Break),
            "img" => {
                if let Some(picture) = image(e, palette, None) {
                    pieces.push(Piece::Picture(picture));
                }
            }
            "picture" => {
                // The <img> inside is the fallback every browser shows.
                for child in &e.children {
                    inline(child, palette, look, pieces);
                }
            }
            "script" | "style" | "template" => {}
            _ => {
                let look = look.with_tag(e);
                for child in &e.children {
                    inline(child, palette, look, pieces);
                }
            }
        },
    }
}

/// An `<img>`: its `width` / `height` (pixels or percent), else its own
/// size, never wider than the column. Without an image loader (placeholder
/// policy), its alt text.
fn image(e: &Element, palette: &Palette, line: Option<gpui::Pixels>) -> Option<AnyElement> {
    let src = e.attr("src").or_else(|| e.attr("data-src"))?;
    let alt = e.attr("alt").unwrap_or("").to_string();
    let Some(source) = image_source(src) else {
        let label = if alt.is_empty() { src.to_string() } else { alt };
        return Some(div().text_color(palette.muted).child(format!("[{label}]")).into_any_element());
    };
    let length = |value: Option<&str>| -> Option<gpui::Length> {
        let value = value?.trim();
        if let Some(percent) = value.strip_suffix('%') {
            return percent.trim().parse::<f32>().ok().map(|p| relative(p / 100.).into());
        }
        value.trim_end_matches("px").trim().parse::<f32>().ok().map(|p| px(p).into())
    };
    let width = length(e.attr("width"));
    let height = length(e.attr("height"));
    if let ImageSource::Resource(gpui::Resource::Path(path)) = &source
        && !path.exists()
    {
        return Some(unavailable(palette, Some(&alt).filter(|a| !a.is_empty()).map(|a| a.as_str()), src, line.unwrap_or(px(15.))));
    }
    let (palette, src_name, size) = (*palette, src.to_string(), line.unwrap_or(px(15.)));
    let picture = img(source)
        .object_fit(ObjectFit::Contain)
        .max_w_full()
        .when_some(width, |i, w| i.w(w))
        .when_some(height, |i, h| i.h(h))
        // An inline picture with no size of its own: a line tall at most
        // until it loads (badges are about that).
        .when(width.is_none() && height.is_none() && line.is_some(), |i| i.max_h(line.unwrap_or(px(16.)) * 1.4))
        .with_fallback(move || unavailable(&palette, Some(alt.as_str()).filter(|a| !a.is_empty()), &src_name, size));
    Some(picture.into_any_element())
}

/// Text exactly as written (for `<pre>`).
fn raw_text(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Element(e) if e.tag == "br" => out.push('\n'),
            Node::Element(e) => out.push_str(&raw_text(&e.children)),
            Node::Comment(_) => {}
        }
    }
    out
}

