//! Slides from Markdown, in [Marp](https://marp.app)'s syntax:
//!
//! - `---` starts a new slide; a document without one is cut at its
//!   `#` and `##` headings (Marp's `headingDivider`);
//! - directives in the front matter and in HTML comments (`<!-- class: lead -->`
//!   for this slide and the next ones, `<!-- _class: lead -->` for this one):
//!   `theme` (default, gaia, uncover), `size` (16:9, 4:3), `headingDivider`,
//!   `class` (lead, invert, columns), `paginate`, `header`, `footer`,
//!   `backgroundColor`, `color`;
//! - `![bg](photo.jpg)` fills the slide, `![bg left:40%](…)` takes a side;
//!   `contain`, `cover`, a percentage and `vertical` as in Marp;
//! - `![w:300](…)` sizes an image;
//! - any other comment is a speaker note.
//!
//! The user's slide settings ([`SlideSettings`]) come first; the document's
//! directives override them. `{title}` in a header or footer is the
//! document's title.
//!
//! The deck is laid out with Typst like the PDF export, so what Washi shows
//! and the exported PDF are the same pages. Content too long for its slide is
//! scaled down to fit.

use markdown::mdast::Node;
use note_core::settings::SlideSettings;
use typst_layout::PagedDocument;

use crate::pdf::{self, Writer, font_list, lit};
use crate::{Options, parse};

/// Virtual files (pictures) of a Typst source: name and bytes.
type Files = Vec<(String, Vec<u8>)>;

/// Slide sizes in pt: Marp's 1280 × 720 and 960 × 720 px.
const WIDE: (f32, f32) = (960., 540.);
const STANDARD: (f32, f32) = (720., 540.);
const PAD_X: f32 = 58.;
const PAD_Y: f32 = 46.;
const GUTTER: f32 = 34.;

/// A laid-out deck.
pub struct Deck {
    doc: PagedDocument,
    /// Speaker notes, one entry per slide (empty when there are none).
    pub notes: Vec<String>,
}

impl Deck {
    pub fn len(&self) -> usize {
        self.doc.pages().len()
    }

    pub fn is_empty(&self) -> bool {
        self.doc.pages().is_empty()
    }

    /// Width over height.
    pub fn aspect(&self) -> f32 {
        let Some(page) = self.doc.pages().first() else { return 16. / 9. };
        let size = page.frame.size();
        (size.x.to_pt() / size.y.to_pt().max(1.)) as f32
    }

    /// Slide `index` as RGBA pixels, `width_px` wide.
    pub fn render(&self, index: usize, width_px: u32) -> Option<image::RgbaImage> {
        let page = self.doc.pages().get(index)?;
        let width_pt = page.frame.size().x.to_pt().max(1.);
        let options = typst_render::RenderOptions {
            pixel_per_pt: typst::utils::Scalar::new(width_px as f64 / width_pt),
            ..Default::default()
        };
        let pixmap = typst_render::render(page, &options);
        // Slides are opaque, so premultiplied alpha is plain RGBA.
        image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take())
    }

    pub fn pdf(&self) -> Result<Vec<u8>, String> {
        pdf::pdf(&self.doc)
    }
}

/// Lay out the slides of `markdown`.
pub fn compile(markdown: &str, options: &Options) -> Result<Deck, String> {
    let (source, files, notes) = to_typst(markdown, options);
    let doc = pdf::compile(source, &files)?;
    Ok(Deck { doc, notes })
}

/// The slides as a PDF, one page each.
pub fn to_pdf(markdown: &str, options: &Options) -> Result<Vec<u8>, String> {
    compile(markdown, options)?.pdf()
}

// ---- directives --------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Theme {
    Default,
    Gaia,
    Uncover,
}

/// Directives that hold for the whole deck.
#[derive(Clone, Debug)]
struct Global {
    theme: Theme,
    size: (f32, f32),
    heading_divider: Option<u8>,
    /// Dark slides by default (from the settings); `invert` flips a slide.
    dark: bool,
}

/// Directives of one slide, inherited by the following ones unless set with
/// a leading `_`.
#[derive(Clone, Default, Debug)]
struct Local {
    class: Vec<String>,
    paginate: bool,
    header: String,
    footer: String,
    background: Option<String>,
    color: Option<String>,
}

const GLOBAL_KEYS: &[&str] = &["theme", "size", "headingDivider", "marp", "title", "author", "description", "lang", "math", "style", "url", "image"];
const LOCAL_KEYS: &[&str] = &["class", "paginate", "header", "footer", "backgroundColor", "color", "backgroundImage"];

/// `key: value` lines; `None` when some line is not one of Marp's directives
/// (then the comment is a note).
fn directives(text: &str) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (key, value) = line.split_once(':')?;
        let key = key.trim();
        let bare = key.strip_prefix('_').unwrap_or(key);
        let known = LOCAL_KEYS.contains(&bare) || (key == bare && GLOBAL_KEYS.contains(&bare));
        if !known {
            return None;
        }
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
        out.push((key.to_string(), value));
    }
    (!out.is_empty()).then_some(out)
}

fn apply_global(global: &mut Global, key: &str, value: &str) {
    match key {
        "theme" => {
            global.theme = match value.to_ascii_lowercase().as_str() {
                "gaia" => Theme::Gaia,
                "uncover" => Theme::Uncover,
                _ => Theme::Default,
            }
        }
        "size" => global.size = if value.trim() == "4:3" { STANDARD } else { WIDE },
        "headingDivider" => {
            // A number, or a list of levels: `[1, 2]`.
            global.heading_divider = value
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .filter_map(|n| n.trim().parse::<u8>().ok())
                .max()
                .map(|n| n.clamp(1, 6));
        }
        _ => {}
    }
}

fn apply_local(local: &mut Local, key: &str, value: &str) {
    match key {
        "class" => local.class = value.split_whitespace().map(str::to_string).collect(),
        "paginate" => local.paginate = value.eq_ignore_ascii_case("true"),
        "header" => local.header = value.to_string(),
        "footer" => local.footer = value.to_string(),
        "backgroundColor" => local.background = color(value),
        "color" => local.color = color(value),
        _ => {}
    }
}

/// A CSS color as `#rrggbb`: hex, or one of the common names.
fn color(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    if let Some(hex) = value.strip_prefix('#')
        && hex.chars().all(|c| c.is_ascii_hexdigit())
    {
        return match hex.len() {
            3 => Some(format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>())),
            6 => Some(format!("#{hex}")),
            8 => Some(format!("#{}", &hex[..6])),
            _ => None,
        };
    }
    let named = match value.as_str() {
        "white" => "#ffffff",
        "black" => "#000000",
        "red" => "#ff0000",
        "green" => "#008000",
        "blue" => "#0000ff",
        "navy" => "#000080",
        "teal" => "#008080",
        "gray" | "grey" => "#808080",
        "silver" => "#c0c0c0",
        "orange" => "#ffa500",
        "yellow" => "#ffff00",
        "purple" => "#800080",
        "pink" => "#ffc0cb",
        "brown" => "#a52a2a",
        _ => return None,
    };
    Some(named.into())
}

fn is_dark(hex: &str) -> bool {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    let (r, g, b) = ((n >> 16) & 0xff, (n >> 8) & 0xff, n & 0xff);
    (299 * r + 587 * g + 114 * b) / 1000 < 128
}

/// Colors of a theme: background, text, links.
fn palette(theme: Theme, invert: bool) -> (&'static str, &'static str, &'static str) {
    match (theme, invert) {
        (Theme::Default, false) => ("#ffffff", "#24292f", "#0969da"),
        (Theme::Default, true) => ("#0d1117", "#e6edf3", "#58a6ff"),
        (Theme::Gaia, false) => ("#fff8e1", "#455a64", "#0288d1"),
        (Theme::Gaia, true) => ("#455a64", "#fff8e1", "#81d4fa"),
        (Theme::Uncover, false) => ("#fdfcff", "#202228", "#009dd5"),
        (Theme::Uncover, true) => ("#202228", "#fdfcff", "#1fa6e0"),
    }
}

// ---- backgrounds ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Full,
    Left(f32),
    Right(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fit {
    Cover,
    Contain,
    Scale(f32),
}

#[derive(Clone, Debug)]
struct Background {
    url: String,
    fit: Fit,
    side: Side,
    vertical: bool,
}

/// Marp's `bg` keywords in an image's alt text; `None` for a plain image.
fn background(alt: &str, url: &str) -> Option<Background> {
    let words: Vec<&str> = alt.split_whitespace().collect();
    if !words.contains(&"bg") {
        return None;
    }
    let mut bg = Background { url: url.to_string(), fit: Fit::Cover, side: Side::Full, vertical: false };
    let percent = |s: &str| s.strip_suffix('%').and_then(|n| n.parse::<f32>().ok()).map(|n| (n / 100.).clamp(0.05, 0.95));
    for word in words {
        match word {
            "contain" | "fit" | "auto" => bg.fit = Fit::Contain,
            "cover" => bg.fit = Fit::Cover,
            "vertical" => bg.vertical = true,
            "left" => bg.side = Side::Left(0.5),
            "right" => bg.side = Side::Right(0.5),
            w => {
                if let Some(ratio) = w.strip_prefix("left:").and_then(percent) {
                    bg.side = Side::Left(ratio);
                } else if let Some(ratio) = w.strip_prefix("right:").and_then(percent) {
                    bg.side = Side::Right(ratio);
                } else if let Some(scale) = w.strip_suffix('%').and_then(|n| n.parse::<f32>().ok()) {
                    bg.fit = Fit::Scale((scale / 100.).clamp(0.01, 1.));
                }
            }
        }
    }
    Some(bg)
}

// ---- slides ----------------------------------------------------------------------

#[derive(Default)]
struct Slide {
    content: Vec<Node>,
    backgrounds: Vec<Background>,
    notes: Vec<String>,
    /// `(key, value)` directives in order.
    directives: Vec<(String, String)>,
    /// Anything at all, comments included.
    touched: bool,
}

fn comment(node: &Node) -> Option<&str> {
    let Node::Html(html) = node else { return None };
    let text = html.value.trim();
    text.strip_prefix("<!--")?.strip_suffix("-->").map(str::trim)
}

/// Cut the document into slides and read the front matter, over the
/// user's settings.
fn split(root: &Node, settings: &SlideSettings) -> (Global, Local, Vec<Slide>) {
    let mut global = Global { theme: Theme::Default, size: WIDE, heading_divider: None, dark: settings.dark };
    apply_global(&mut global, "theme", &settings.theme);
    apply_global(&mut global, "size", &settings.size);
    let mut defaults = Local {
        paginate: settings.paginate,
        header: settings.header.clone(),
        footer: settings.footer.clone(),
        ..Default::default()
    };
    let children: Vec<Node> = root.children().cloned().unwrap_or_default();
    for node in &children {
        if let Node::Yaml(yaml) = node {
            for line in yaml.value.lines() {
                let Some((key, value)) = line.split_once(':') else { continue };
                let (key, value) = (key.trim(), value.trim().trim_matches(|c| c == '"' || c == '\''));
                apply_global(&mut global, key, value);
                apply_local(&mut defaults, key, value);
            }
        }
    }
    // Directives in comments may set the deck-wide ones too.
    for node in &children {
        if let Some(found) = comment(node).and_then(directives) {
            for (key, value) in found {
                apply_global(&mut global, &key, &value);
            }
        }
    }
    let has_rules = children.iter().any(|n| matches!(n, Node::ThematicBreak(_)));
    let divider = global.heading_divider.or(if has_rules { None } else { Some(2) });

    let mut slides = vec![Slide::default()];
    for node in children {
        let current = slides.last_mut().expect("one slide at least");
        match &node {
            Node::Yaml(_) | Node::Toml(_) => continue,
            Node::ThematicBreak(_) => {
                slides.push(Slide { touched: true, ..Default::default() });
                continue;
            }
            Node::Heading(h) if divider.is_some_and(|d| h.depth <= d) && !current.content.is_empty() => {
                slides.push(Slide { touched: true, ..Default::default() });
            }
            _ => {}
        }
        let current = slides.last_mut().expect("one slide at least");
        current.touched = true;
        if let Some(text) = comment(&node) {
            match directives(text) {
                Some(found) => current.directives.extend(found),
                None => current.notes.push(text.to_string()),
            }
            continue;
        }
        if let Node::Paragraph(p) = &node {
            let mut kept = Vec::new();
            for child in &p.children {
                match child {
                    Node::Image(img) => match background(&img.alt, &img.url) {
                        Some(bg) => current.backgrounds.push(bg),
                        None => kept.push(child.clone()),
                    },
                    other => kept.push(other.clone()),
                }
            }
            let blank = kept.iter().all(|n| match n {
                Node::Text(t) => t.value.trim().is_empty(),
                Node::Break(_) => true,
                _ => false,
            });
            if !blank {
                let mut p = p.clone();
                p.children = kept;
                current.content.push(Node::Paragraph(p));
            }
            continue;
        }
        current.content.push(node);
    }
    slides.retain(|s| s.touched);
    if slides.is_empty() {
        slides.push(Slide::default());
    }
    (global, defaults, slides)
}

/// The Typst source of the deck, the files it refers to, and the notes
/// (exposed for tests).
pub fn to_typst(markdown: &str, options: &Options) -> (String, Files, Vec<String>) {
    let root = parse(markdown);
    let (global, mut inherited, slides) = split(&root, &options.slides);
    let mut w = Writer::new(&root, options);
    w.diagram_scale = 1.6;
    preamble(&mut w, options, &global);
    let mut notes = Vec::new();
    for (index, slide) in slides.iter().enumerate() {
        let mut local = inherited.clone();
        for (key, value) in &slide.directives {
            match key.strip_prefix('_') {
                Some(key) => apply_local(&mut local, key, value),
                None => {
                    apply_local(&mut local, key, value);
                    apply_local(&mut inherited, key, value);
                }
            }
        }
        local.header = local.header.replace("{title}", &options.title);
        local.footer = local.footer.replace("{title}", &options.title);
        write_slide(&mut w, &global, &local, slide, index + 1);
        notes.push(slide.notes.join("\n\n"));
    }
    (w.out, w.files, notes)
}

fn preamble(w: &mut Writer, options: &Options, global: &Global) {
    let family = options.slides.font_family.as_deref().or(options.font_family.as_deref());
    let text = font_list(family, &["Helvetica Neue", "Arial", "Liberation Sans", "Noto Sans", "DejaVu Sans", "PT Sans", "Libertinus Serif"]);
    let mono = font_list(options.mono_font_family.as_deref(), &["Menlo", "SF Mono", "Consolas", "DejaVu Sans Mono", "Liberation Mono", "Noto Sans Mono"]);
    let (width, height) = global.size;
    let heading = if global.theme == Theme::Uncover { "1.7em" } else { "1.8em" };
    w.out.push_str(&format!(
        r##"#set document(title: {title})
#set page(width: {width}pt, height: {height}pt)
#set text(font: {text}, size: 28pt, fallback: true)
#set par(leading: 0.55em, spacing: 0.85em)
#set super(typographic: false, size: 0.7em, baseline: -0.45em)
#set sub(typographic: false, size: 0.7em, baseline: 0.2em)
#set list(spacing: 0.55em)
#set enum(spacing: 0.55em)
#show heading: set block(above: 0.5em, below: 0.6em)
#show heading.where(level: 1): set text(size: {heading})
#show heading.where(level: 2): set text(size: 1.5em)
#show heading.where(level: 3): set text(size: 1.2em)
#show raw: set text(font: {mono}, size: 0.8em)
#set table(inset: 8pt)
#show table.cell.where(y: 0): set text(weight: "bold")

// Content taller than its slide is scaled down to fit.
#let fit(body) = layout(size => {{
  let h = measure(block(width: size.width, body)).height
  if h <= size.height {{ body }} else {{
    let f = size.height / h
    scale(f * 100%, origin: top + left, reflow: true, block(width: size.width / f, body))
  }}
}})

#let slide(fg: black, bg: white, accent: blue, margin: 0pt, background: none, header: none, footer: none, center-x: false, center-y: true, body) = {{
  set text(fill: fg)
  show link: set text(fill: accent)
  show raw.where(block: true): block.with(fill: fg.transparentize(92%), inset: 12pt, radius: 6pt, width: 100%)
  show raw.where(block: false): box.with(fill: fg.transparentize(90%), inset: (x: 3pt), outset: (y: 3pt), radius: 3pt)
  show quote.where(block: true): it => block(inset: (left: 16pt), stroke: (left: 3pt + fg.transparentize(70%)), text(fill: fg.transparentize(25%), it.body))
  set table(stroke: 0.75pt + fg.transparentize(70%))
  set line(stroke: 0.75pt + fg.transparentize(70%))
  // Centered slides center lists as a whole, their lines still flush left.
  show list: it => if center-x {{ box(align(left, it)) }} else {{ it }}
  show enum: it => if center-x {{ box(align(left, it)) }} else {{ it }}
  page(fill: bg, margin: margin, background: background, header: header, footer: footer, header-ascent: 40%, footer-descent: 40%)[
    #set align(if center-x {{ center }} else {{ left }})
    #align(if center-y {{ horizon }} else {{ top }}, fit(body))
  ]
}}

"##,
        title = lit(&options.title),
    ));
}

fn write_slide(w: &mut Writer, global: &Global, local: &Local, slide: &Slide, number: usize) {
    let (width, height) = global.size;
    let has = |class: &str| local.class.iter().any(|c| c == class);
    let (bg, fg, accent) = palette(global.theme, global.dark != has("invert"));
    let bg = local.background.clone().unwrap_or_else(|| bg.to_string());
    let fg = local.color.clone().unwrap_or_else(|| fg.to_string());
    w.ink = fg.clone();
    w.dark = is_dark(&bg);

    // A side picture narrows the content to the other side.
    let side = slide.backgrounds.iter().map(|b| b.side).find(|s| *s != Side::Full).unwrap_or(Side::Full);
    let (left, right) = match side {
        Side::Full => (PAD_X, PAD_X),
        Side::Left(r) => (width * r + PAD_X * 0.8, PAD_X),
        Side::Right(r) => (PAD_X, width * r + PAD_X * 0.8),
    };
    let content_width = width - left - right;
    let background = backgrounds(w, &slide.backgrounds, side, width, height);

    let small = |w: &mut Writer, markdown: &str| -> String {
        let root = parse(markdown);
        let inner = w.blocks(root.children().map(|c| c.as_slice()).unwrap_or_default());
        format!("text(size: 0.55em, fill: {}.transparentize(35%))[{inner}]", rgb(&fg))
    };
    let header = if local.header.is_empty() { "none".to_string() } else { small(w, &local.header) };
    let footer_text = if local.footer.is_empty() { "[]".to_string() } else { small(w, &local.footer) };
    let number = if local.paginate { format!("text(size: 0.55em, fill: {}.transparentize(35%))[{number}]", rgb(&fg)) } else { "[]".into() };
    let footer = if local.footer.is_empty() && !local.paginate {
        "none".to_string()
    } else {
        format!("grid(columns: (1fr, auto), align: (left, right), {footer_text}, {number})")
    };

    let lead = has("lead");
    let center_x = lead || global.theme == Theme::Uncover;
    let center_y = lead || global.theme != Theme::Gaia;
    let body = if has("columns") { columns(w, &slide.content, content_width) } else {
        w.text_width = content_width;
        w.blocks(&slide.content)
    };
    w.out.push_str(&format!(
        "#slide(fg: {fg}, bg: {bg}, accent: {accent}, margin: (left: {left:.1}pt, right: {right:.1}pt, top: {PAD_Y}pt, bottom: {PAD_Y}pt), background: {background}, header: {header}, footer: {footer}, center-x: {center_x}, center-y: {center_y})[\n{body}\n]\n\n",
        fg = rgb(&fg),
        bg = rgb(&bg),
        accent = rgb(accent),
    ));
}

fn rgb(hex: &str) -> String {
    format!("rgb({})", lit(hex))
}

/// The `columns` layout: a heading on top, then one column per subheading,
/// or per block when there are none.
fn columns(w: &mut Writer, content: &[Node], width: f32) -> String {
    let (title, rest) = match content.split_first() {
        Some((first @ Node::Heading(_), rest)) => (Some(first), rest),
        _ => (None, content),
    };
    let mut groups: Vec<Vec<Node>> = Vec::new();
    if rest.iter().any(|n| matches!(n, Node::Heading(_))) {
        for node in rest {
            if matches!(node, Node::Heading(_)) || groups.is_empty() {
                groups.push(Vec::new());
            }
            groups.last_mut().expect("a group").push(node.clone());
        }
    } else {
        groups = rest.iter().map(|n| vec![n.clone()]).collect();
    }
    let count = groups.len().max(1);
    let mut out = String::new();
    if let Some(title) = title {
        w.text_width = width;
        out.push_str(&w.blocks(std::slice::from_ref(title)));
        out.push_str("\n\n");
    }
    w.text_width = (width - GUTTER * (count as f32 - 1.)) / count as f32;
    let cells: Vec<String> = groups.iter().map(|g| format!("[{}]", w.blocks(g))).collect();
    out.push_str(&format!(
        "#grid(columns: ({}), column-gutter: {GUTTER}pt, align: top, {});",
        vec!["1fr"; count].join(", "),
        cells.join(", ")
    ));
    out
}

/// The `background:` argument of a slide: its pictures, side by side (or
/// stacked with `vertical`) over the whole slide or its picture side.
fn backgrounds(w: &mut Writer, list: &[Background], side: Side, width: f32, height: f32) -> String {
    // A picture that can't be loaded leaves a placeholder with its name.
    let pictures: Vec<(Option<String>, &str, Fit)> =
        list.iter().map(|bg| (w.picture(&bg.url), bg.url.as_str(), bg.fit)).collect();
    if pictures.is_empty() {
        return "none".into();
    }
    let (x, area) = match side {
        Side::Full => (0., width),
        Side::Left(r) => (0., width * r),
        Side::Right(r) => (width * (1. - r), width * r),
    };
    let vertical = list.iter().any(|b| b.vertical);
    let n = pictures.len() as f32;
    let (cell_w, cell_h) = if vertical { (area, height / n) } else { (area / n, height) };
    let cells: Vec<String> = pictures
        .iter()
        .enumerate()
        .map(|(i, (name, url, fit))| {
            let (dx, dy) = if vertical { (x, cell_h * i as f32) } else { (x + cell_w * i as f32, 0.) };
            let Some(name) = name else {
                let missing = format!(
                    "block(width: 100%, height: 100%, fill: luma(128).transparentize(82%), align(center + horizon, text(size: 0.55em, fill: luma(110), {})))",
                    lit(url)
                );
                return format!("place(top + left, dx: {dx:.1}pt, dy: {dy:.1}pt, box(width: {cell_w:.1}pt, height: {cell_h:.1}pt, clip: true, {missing}))");
            };
            let image = match fit {
                Fit::Cover => format!("image({}, width: 100%, height: 100%, fit: \"cover\")", lit(name)),
                Fit::Contain => format!("image({}, width: 100%, height: 100%, fit: \"contain\")", lit(name)),
                Fit::Scale(s) => format!(
                    "align(center + horizon, image({}, width: {:.1}pt, height: {:.1}pt, fit: \"contain\"))",
                    lit(name),
                    cell_w * s,
                    cell_h * s
                ),
            };
            format!("place(top + left, dx: {dx:.1}pt, dy: {dy:.1}pt, box(width: {cell_w:.1}pt, height: {cell_h:.1}pt, clip: true, {image}))")
        })
        .collect();
    format!("[{}]", cells.iter().map(|c| format!("#{c};")).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Options {
        Options { title: "Слайды".into(), ..Default::default() }
    }

    const DECK: &str = "---\nmarp: true\ntheme: gaia\npaginate: true\nfooter: Washi\n---\n\n<!-- _class: lead -->\n# Отчёт\n\nноябрь\n\n---\n\n## Что сделали\n\n- релиз\n- $x^2$\n\n<!-- Не забыть про брю. -->\n\n---\n\n![bg left:40%](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==)\n\n## Картинка слева\n\nТекст\n\n---\n\n<!-- _class: columns invert -->\n## Плюсы и минусы\n\n### Плюсы\n\n- быстро\n\n### Минусы\n\n- нет\n";

    #[test]
    fn splits_on_rules_and_reads_directives() {
        let root = parse(DECK);
        let (global, defaults, slides) = split(&root, &SlideSettings::default());
        assert_eq!(global.theme, Theme::Gaia);
        assert!(defaults.paginate);
        assert_eq!(defaults.footer, "Washi");
        assert_eq!(slides.len(), 4);
        assert_eq!(slides[0].directives, vec![("_class".to_string(), "lead".to_string())]);
        assert_eq!(slides[1].notes, vec!["Не забыть про брю.".to_string()]);
        assert_eq!(slides[2].backgrounds.len(), 1);
        assert_eq!(slides[2].backgrounds[0].side, Side::Left(0.4));
        assert_eq!(slides[2].content.len(), 2, "the background paragraph is gone");
    }

    #[test]
    fn without_rules_headings_cut_slides() {
        let root = parse("# Заголовок\n\nвступление\n\n## Первый\n\nтекст\n\n### Подраздел\n\n## Второй\n");
        let (_, _, slides) = split(&root, &SlideSettings::default());
        assert_eq!(slides.len(), 3);
        let root = parse("---\nheadingDivider: 3\n---\n\n## A\n\n### B\n\ntext\n");
        assert_eq!(split(&root, &SlideSettings::default()).2.len(), 2);
    }

    #[test]
    fn directive_comments_and_notes() {
        assert_eq!(directives("_class: lead"), Some(vec![("_class".into(), "lead".into())]));
        assert_eq!(directives("paginate: true\nheader: \"Q4\""), Some(vec![("paginate".into(), "true".into()), ("header".into(), "Q4".into())]));
        assert_eq!(directives("Напомнить: про цифры"), None, "a note with a colon");
        assert_eq!(directives("_theme: gaia"), None, "global directives have no local form");
        assert_eq!(color("#abc").as_deref(), Some("#aabbcc"));
        assert_eq!(color("White").as_deref(), Some("#ffffff"));
        let bg = background("bg right:30% contain", "x.png").unwrap();
        assert_eq!((bg.side, bg.fit), (Side::Right(0.3), Fit::Contain));
        assert!(background("w:200 a bag", "x.png").is_none());
    }

    #[test]
    fn local_directives_carry_over_unless_underscored() {
        let (source, _, notes) = to_typst("# A\n\n<!-- class: invert -->\n\n---\n\n# B\n\n<!-- _class: lead -->\n\n---\n\n# C\n", &options());
        assert_eq!(notes.len(), 3);
        let dark = format!("bg: {}", rgb("#0d1117"));
        assert_eq!(source.matches(&dark).count(), 2, "invert on A and C; B is lead only");
    }

    #[test]
    fn deck_compiles_to_one_page_per_slide() {
        let long: String = (0..60).map(|i| format!("- пункт {i}\n")).collect();
        let markdown = format!("{DECK}\n---\n\n## Длинный\n\n{long}");
        let deck = compile(&markdown, &options()).expect("compiles");
        assert_eq!(deck.len(), 5, "overflowing content is scaled, not spilled");
        assert_eq!(deck.notes[1], "Не забыть про брю.");
        assert!((deck.aspect() - 16. / 9.).abs() < 0.01);
        let image = deck.render(0, 640).expect("rendered");
        assert_eq!((image.width(), image.height()), (640, 360));
        let pdf = deck.pdf().unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }

    #[test]
    fn settings_are_defaults_the_document_overrides() {
        let mut options = options();
        options.slides = SlideSettings {
            theme: "gaia".into(),
            dark: true,
            paginate: false,
            footer: "{title} · ACME".into(),
            ..Default::default()
        };
        let (source, _, _) = to_typst("# A\n\n---\n\n<!-- _class: invert -->\n# B\n", &options);
        assert_eq!(source.matches(&format!("bg: {}", rgb("#455a64"))).count(), 1, "dark gaia on A");
        assert_eq!(source.matches(&format!("bg: {}", rgb("#fff8e1"))).count(), 1, "invert makes B light");
        assert!(source.contains("Слайды · ACME"), "{{title}} in the footer");
        let (source, _, _) = to_typst("---\ntheme: uncover\npaginate: true\nfooter: Своё\n---\n\n# A\n", &options);
        assert!(source.contains(&format!("bg: {}", rgb("#202228"))), "the document's theme, still dark");
        assert!(source.contains("Своё") && !source.contains("ACME"));
        assert!(source.contains("[1]"), "page numbers from the document");
    }

    #[test]
    fn empty_document_is_one_blank_slide() {
        let deck = compile("", &options()).unwrap();
        assert_eq!(deck.len(), 1);
        let deck = compile("---\nsize: 4:3\n---\n\nтекст\n", &options()).unwrap();
        assert_eq!(deck.len(), 1);
        assert!((deck.aspect() - 4. / 3.).abs() < 0.01);
    }
}
