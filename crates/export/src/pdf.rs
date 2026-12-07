//! PDF through Typst: the Markdown tree becomes Typst markup, compiled with
//! the system's fonts. Pictures (images, diagrams, formulas) are handed to
//! Typst as virtual files; diagrams and formulas stay vector.
//!
//! Text never goes into Typst markup directly: every piece is a string
//! literal (`#"…";`), so no character of the document can be read as Typst
//! syntax. Each embedded expression ends with `;`, so what follows it can
//! never become its argument.

use std::collections::HashMap;
use std::fmt::Write as _;

use markdown::mdast::{AlignKind, Node};
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;
use typst_as_lib::typst_kit_options::TypstKitFontOptions;

use crate::assets::{self, Downloads, Picture};
use crate::{Options, definitions, footnotes, highlight_spans, image_urls, is_toc, parse};

/// Text width of an A4 page with 2.2 cm side margins, in pt.
const TEXT_WIDTH_PT: f32 = 470.;

/// Markdown nodes to Typst markup; the slides use it too.
pub(crate) struct Writer<'a> {
    pub out: String,
    pub files: Vec<(String, Vec<u8>)>,
    options: &'a Options,
    defs: HashMap<String, (String, Option<String>)>,
    notes: HashMap<String, Vec<Node>>,
    downloads: Downloads,
    /// Widest a picture may be, in pt.
    pub text_width: f32,
    /// Color of formulas.
    pub ink: String,
    /// Dark background: Mermaid's dark theme.
    pub dark: bool,
    /// Diagrams' size relative to their natural one.
    pub diagram_scale: f32,
}

pub fn to_pdf(markdown: &str, options: &Options) -> Result<Vec<u8>, String> {
    let (source, files) = to_typst(markdown, options);
    pdf(&compile(source, &files)?)
}

/// The pages a PDF export would have, laid out, to show before exporting.
pub struct Pages {
    doc: PagedDocument,
}

impl Pages {
    pub fn len(&self) -> usize {
        self.doc.pages().len()
    }

    pub fn is_empty(&self) -> bool {
        self.doc.pages().is_empty()
    }

    /// Page `index` as RGBA pixels, `width_px` wide.
    pub fn render(&self, index: usize, width_px: u32) -> Option<image::RgbaImage> {
        render_page(self.doc.pages().get(index)?, width_px)
    }
}

/// Lay out `markdown` as the PDF export would.
pub fn layout(markdown: &str, options: &Options) -> Result<Pages, String> {
    let (source, files) = to_typst(markdown, options);
    Ok(Pages { doc: compile(source, &files)? })
}

/// A page as RGBA pixels, `width_px` wide. Pages are opaque (white unless
/// filled), so premultiplied alpha is plain RGBA.
pub(crate) fn render_page(page: &typst_layout::Page, width_px: u32) -> Option<image::RgbaImage> {
    let width_pt = page.frame.size().x.to_pt().max(1.);
    let options = typst_render::RenderOptions {
        pixel_per_pt: typst::utils::Scalar::new(width_px as f64 / width_pt),
        ..Default::default()
    };
    let pixmap = typst_render::render(page, &options);
    image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take())
}

/// Lay out Typst `source` that refers to `files`, with the system's fonts.
pub(crate) fn compile(source: String, files: &[(String, Vec<u8>)]) -> Result<PagedDocument, String> {
    let engine = TypstEngine::builder()
        .with_static_source_file_resolver([("main.typ", source)])
        .with_static_file_resolver(files.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())))
        .search_fonts_with(TypstKitFontOptions::default().include_system_fonts(true).include_dirs(assets::extra_font_dirs()))
        .build();
    engine.compile("main.typ").output.map_err(|e| format!("Typst: {e:?}"))
}

pub(crate) fn pdf(doc: &PagedDocument) -> Result<Vec<u8>, String> {
    typst_pdf::pdf(doc, &Default::default()).map_err(|e| format!("PDF: {e:?}"))
}

/// The Typst source and the files it refers to (exposed for tests).
pub fn to_typst(markdown: &str, options: &Options) -> (String, Vec<(String, Vec<u8>)>) {
    let root = parse(markdown);
    let mut w = Writer::new(&root, options);
    w.preamble(markdown);
    for node in root.children().into_iter().flatten() {
        w.block(node);
    }
    (w.out, w.files)
}

/// A Typst string literal.
pub(crate) fn lit(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Text fonts for Latin, Greek and Cyrillic, as the systems name them.
pub(crate) const TEXT_FONTS: &[&str] =
    &["Helvetica Neue", "Arial", "Liberation Sans", "Noto Sans", "DejaVu Sans", "PT Sans", "Source Sans Pro", "Libertinus Serif"];
/// Code fonts.
pub(crate) const MONO_FONTS: &[&str] = &["Menlo", "SF Mono", "Consolas", "DejaVu Sans Mono", "Liberation Mono", "Noto Sans Mono", "Droid Sans Mono"];

/// The fonts Typst tries in turn: the chosen `family`, `base`, then fonts for
/// the scripts `base` lacks, in the order `text` wants them.
pub(crate) fn font_list(family: Option<&str>, base: &[&str], text: &str) -> String {
    let names: Vec<String> = family.into_iter().chain(base.iter().copied()).chain(script_fonts(text)).map(lit).collect();
    format!("({},)", names.join(", "))
}

/// Fonts for the scripts besides Latin that `text` uses, best first. They
/// are named because Typst's own fallback takes the font with the shortest
/// name that has the character: on iOS LastResort, which draws boxes, or a
/// keyboard font, and on a Mac a Chinese serif for Japanese. Only the
/// scripts the text has: Typst loads each font of the list in turn until one
/// has the character, and the CJK ones are tens of megabytes each.
pub(crate) fn script_fonts(text: &str) -> Vec<&'static str> {
    let scripts = Scripts::of(text);
    let han = scripts.kana + scripts.hangul + scripts.han > 0;
    let han = if han { scripts.han_fonts().to_vec() } else { Vec::new() };
    let devanagari = if scripts.devanagari > 0 { DEVANAGARI } else { &[] };
    let thai = if scripts.thai > 0 { THAI } else { &[] };
    han.into_iter().chain([devanagari, thai]).flatten().copied().collect()
}

const JAPANESE: &[&str] = &["Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", "Noto Sans JP", "Yu Gothic", "Meiryo"];
// PingFang keeps its outlines in a table (hvgl) Typst can't read: a Mac has
// Hiragino Sans GB and Heiti too, the iOS app brings Noto Sans SC and TC.
const SIMPLIFIED: &[&str] = &["Hiragino Sans GB", "Heiti SC", "Noto Sans CJK SC", "Noto Sans SC", "Microsoft YaHei"];
const TRADITIONAL: &[&str] = &["Heiti TC", "Noto Sans CJK TC", "Noto Sans TC", "Microsoft JhengHei"];
const KOREAN: &[&str] = &["Apple SD Gothic Neo", "Noto Sans CJK KR", "Noto Sans KR", "Malgun Gothic"];
const DEVANAGARI: &[&str] = &["Kohinoor Devanagari", "Noto Sans Devanagari", "Nirmala UI"];
const THAI: &[&str] = &["Thonburi", "Noto Sans Thai", "Leelawadee UI"];

/// How many characters of each script a text has.
#[derive(Default)]
struct Scripts {
    kana: usize,
    hangul: usize,
    han: usize,
    /// Han characters only simplified or only traditional Chinese writes so.
    simplified: usize,
    traditional: usize,
    devanagari: usize,
    thai: usize,
}

impl Scripts {
    fn of(text: &str) -> Self {
        // Common characters, as simplified and as traditional Chinese write them.
        const SIMPLIFIED_ONLY: &str = "这个们来时会为说对发国过还问间现开关见长门东车书学习无与没样经头话从动给进实电让认请写读语计节务专区钱觉边";
        const TRADITIONAL_ONLY: &str = "這個們來時會為說對發國過還問間現開關見長門東車書學習無與沒樣經頭話從動給進實電讓認請寫讀語計節務專區錢覺邊";
        let mut s = Scripts::default();
        for c in text.chars() {
            match c {
                '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' => s.kana += 1,
                '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{ac00}'..='\u{d7af}' => s.hangul += 1,
                '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' => {
                    s.han += 1;
                    s.simplified += SIMPLIFIED_ONLY.contains(c) as usize;
                    s.traditional += TRADITIONAL_ONLY.contains(c) as usize;
                }
                '\u{0900}'..='\u{097f}' => s.devanagari += 1,
                '\u{0e00}'..='\u{0e7f}' => s.thai += 1,
                _ => {}
            }
        }
        s
    }

    /// Fonts with Han characters, in the shapes of the text's language:
    /// Japanese when it has kana, Korean when it has Hangul, otherwise
    /// Chinese, traditional when most of its characters that the two write
    /// differently are.
    fn han_fonts(&self) -> [&'static [&'static str]; 4] {
        if self.kana > 0 && self.kana >= self.hangul {
            [JAPANESE, TRADITIONAL, SIMPLIFIED, KOREAN]
        } else if self.hangul > 0 {
            [KOREAN, TRADITIONAL, SIMPLIFIED, JAPANESE]
        } else if self.traditional > self.simplified {
            [TRADITIONAL, SIMPLIFIED, JAPANESE, KOREAN]
        } else {
            [SIMPLIFIED, TRADITIONAL, JAPANESE, KOREAN]
        }
    }
}

impl<'a> Writer<'a> {
    pub fn new(root: &Node, options: &'a Options) -> Self {
        Writer {
            out: String::new(),
            files: Vec::new(),
            options,
            defs: definitions(root),
            notes: footnotes(root),
            downloads: Downloads::fetch(image_urls(root)),
            text_width: TEXT_WIDTH_PT,
            ink: assets::BLACK.into(),
            dark: false,
            diagram_scale: 1.,
        }
    }

    fn preamble(&mut self, markdown: &str) {
        let text = font_list(self.options.font_family.as_deref(), TEXT_FONTS, markdown);
        let mono = font_list(self.options.mono_font_family.as_deref(), MONO_FONTS, markdown);
        let _ = write!(
            self.out,
            r##"#set document(title: {title})
#set page(paper: "a4", margin: (x: 2.2cm, y: 2.4cm), numbering: "1")
#set text(font: {text}, size: 11pt, fallback: true)
#set par(leading: 0.7em, spacing: 1.1em)
#set super(typographic: false, size: 0.7em, baseline: -0.45em)
#set sub(typographic: false, size: 0.7em, baseline: 0.2em)
#set footnote.entry(separator: line(length: 30%, stroke: 0.5pt))
#show heading: set block(above: 1.5em, below: 0.8em)
#show heading.where(level: 1): set text(size: 20pt)
#show heading.where(level: 2): set text(size: 16pt)
#show heading.where(level: 3): set text(size: 13pt)
#show raw: set text(font: {mono}, size: 0.9em)
#show raw.where(block: true): block.with(fill: rgb("#f6f8fa"), inset: 10pt, radius: 4pt, width: 100%)
#show raw.where(block: false): box.with(fill: rgb("#eff1f3"), inset: (x: 2pt), outset: (y: 2pt), radius: 2pt)
#show link: set text(fill: rgb("#0969da"))
#show quote.where(block: true): it => block(inset: (left: 12pt), stroke: (left: 2pt + rgb("#d1d9e0")), text(fill: rgb("#59636e"), it.body))
#set table(stroke: 0.5pt + rgb("#d1d9e0"), inset: 6pt)
#show table.cell.where(y: 0): set text(weight: "bold")

"##,
            title = lit(&self.options.title),
        );
    }

    /// The image at `url` as a virtual file; returns its name.
    pub fn picture(&mut self, url: &str) -> Option<String> {
        let picture = assets::load_image(url, self.options.base_dir.as_deref(), &self.downloads)?;
        Some(self.file(&picture))
    }

    /// Add a picture as a virtual file; returns its name.
    fn file(&mut self, picture: &Picture) -> String {
        let name = format!("img/{}.{}", self.files.len(), picture.kind.extension());
        self.files.push((name.clone(), picture.bytes.clone()));
        name
    }

    fn block(&mut self, node: &Node) {
        let content = self.block_content(node);
        if !content.is_empty() {
            self.out.push_str(&content);
            self.out.push_str("\n\n");
        }
    }

    pub fn blocks(&mut self, nodes: &[Node]) -> String {
        let parts: Vec<String> = nodes.iter().map(|n| self.block_content(n)).filter(|s| !s.is_empty()).collect();
        parts.join("\n\n")
    }

    fn block_content(&mut self, node: &Node) -> String {
        match node {
            Node::Heading(h) => format!("#heading(level: {})[{}];", h.depth.clamp(1, 6), self.inlines(&h.children)),
            Node::Paragraph(p) => {
                // Typora's table of contents marker.
                if is_toc(p) {
                    return "#outline(title: none, indent: auto);".into();
                }
                if let [Node::Image(_)] | [Node::ImageReference(_)] = p.children.as_slice() {
                    format!("#align(center)[{}];", self.inlines(&p.children))
                } else {
                    self.inlines(&p.children)
                }
            }
            Node::Blockquote(b) => match crate::alert(&b.children) {
                Some((kind, children)) => {
                    let color = rgb(crate::alert_color(kind));
                    format!(
                        "#block(width: 100%, fill: {color}.transparentize(92%), stroke: (left: 3pt + {color}), inset: (x: 10pt, y: 8pt), radius: (right: 4pt))[#text(fill: {color}, weight: \"bold\")[#{};] #parbreak(); {}];",
                        lit(crate::alert_title(kind)),
                        self.blocks(&children)
                    )
                }
                None => format!("#quote(block: true)[{}];", self.blocks(&b.children)),
            },
            Node::List(list) => {
                let mut items = Vec::new();
                for item in &list.children {
                    let Node::ListItem(item) = item else { continue };
                    let mut body = self.blocks(&item.children);
                    if let Some(checked) = item.checked {
                        body = format!("{}#h(0.35em);{body}", checkbox(checked));
                    }
                    items.push(format!("[{body}]"));
                }
                let tight = !list.spread;
                // A pure task list: the checkboxes are the markers.
                let all_tasks = list.children.iter().all(|i| matches!(i, Node::ListItem(i) if i.checked.is_some()));
                if all_tasks && !list.ordered {
                    return format!("#list(tight: {tight}, marker: [], body-indent: 0pt, {});", items.join(", "));
                }
                if list.ordered {
                    format!("#enum(tight: {tight}, start: {}, {});", list.start.unwrap_or(1), items.join(", "))
                } else {
                    format!("#list(tight: {tight}, {});", items.join(", "))
                }
            }
            Node::Code(code) => match code.lang.as_deref() {
                Some("mermaid") => match assets::mermaid(&code.value, self.dark) {
                    Some(picture) => self.block_picture(&picture, None),
                    None => format!("#raw(block: true, {});", lit(&code.value)),
                },
                Some("math") => self.display_math(&code.value),
                lang => {
                    let lang = lang.map(|l| format!("lang: {}, ", lit(l))).unwrap_or_default();
                    format!("#raw(block: true, {lang}{});", lit(&code.value))
                }
            },
            Node::Math(math) => self.display_math(&math.value),
            Node::Table(table) => {
                let columns = table.align.len().max(1);
                let aligns: Vec<&str> = (0..columns)
                    .map(|c| match table.align.get(c) {
                        Some(AlignKind::Center) => "center",
                        Some(AlignKind::Right) => "right",
                        _ => "left",
                    })
                    .collect();
                let mut cells = Vec::new();
                for (r, row) in table.children.iter().enumerate() {
                    let Node::TableRow(row) = row else { continue };
                    let row_cells: Vec<String> = row
                        .children
                        .iter()
                        .map(|cell| match cell {
                            Node::TableCell(cell) => format!("[{}]", self.inlines(&breakable(&cell.children))),
                            _ => "[]".into(),
                        })
                        .collect();
                    if r == 0 {
                        cells.push(format!("table.header({})", row_cells.join(", ")));
                    } else {
                        cells.extend(row_cells);
                    }
                }
                format!("#table(columns: {columns}, align: ({},), {});", aligns.join(", "), cells.join(", "))
            }
            Node::ThematicBreak(_) => "#line(length: 100%, stroke: 0.5pt + rgb(\"#d1d9e0\"));".into(),
            Node::Html(html) => {
                let nodes = note_core::html::parse(&html.value);
                self.html_blocks(&nodes, None)
            }
            Node::Yaml(_) | Node::Toml(_) | Node::Definition(_) | Node::FootnoteDefinition(_) => String::new(),
            other => match other.children() {
                Some(children) => {
                    let children = children.clone();
                    self.blocks(&children)
                }
                None => String::new(),
            },
        }
    }

    fn display_math(&mut self, tex: &str) -> String {
        match assets::math(tex, true, &self.ink.clone()) {
            Some(picture) => {
                let name = self.file(&picture);
                format!("#align(center, image({}, height: {:.3}em));", lit(&name), picture.height * 1.1)
            }
            None => format!("#raw(block: true, {});", lit(tex)),
        }
    }

    /// A diagram or image as its own block, at natural size but never
    /// wider than the text.
    fn block_picture(&mut self, picture: &Picture, alt: Option<&str>) -> String {
        let name = self.file(picture);
        let width_pt = (picture.width * 0.75 * self.diagram_scale).min(self.text_width);
        let alt = alt.map(|a| format!(", alt: {}", lit(a))).unwrap_or_default();
        format!("#align(center, image({}, width: {width_pt:.1}pt{alt}));", lit(&name))
    }

    fn inlines(&mut self, nodes: &[Node]) -> String {
        // Open inline HTML tags (`<mark>`, `<b>`, `<kbd>`, `<sub>`…), each
        // with the text since it opened; closed, it wraps that text.
        let mut open: Vec<(String, String)> = Vec::new();
        let mut out = String::new();
        for node in nodes {
            if let Node::Html(html) = node
                && let Some((element, closing)) = note_core::html::parse_tag(&html.value)
                && inline_wrapper(&element.tag).is_some()
            {
                if !closing {
                    open.push((element.tag, String::new()));
                } else if let Some(at) = open.iter().rposition(|(tag, _)| *tag == element.tag) {
                    // Close it (and anything left open inside it).
                    while open.len() > at {
                        let (tag, inner) = open.pop().expect("open tag");
                        let wrapped = inline_wrapper(&tag).map_or(inner.clone(), |wrap| wrap(&inner));
                        match open.last_mut() {
                            Some((_, parent)) => parent.push_str(&wrapped),
                            None => out.push_str(&wrapped),
                        }
                    }
                }
                continue;
            }
            let piece = self.inline(node);
            match open.last_mut() {
                Some((_, inner)) => inner.push_str(&piece),
                None => out.push_str(&piece),
            }
        }
        // Never closed: the text as it is.
        for (_, inner) in open {
            out.push_str(&inner);
        }
        out
    }

    fn inline(&mut self, node: &Node) -> String {
        match node {
            Node::Text(t) => highlighted(&t.value.replace('\n', " ")),
            Node::Strong(n) => format!("#strong[{}];", self.inlines(&n.children)),
            Node::Emphasis(n) => format!("#emph[{}];", self.inlines(&n.children)),
            Node::Delete(n) => format!("#strike[{}];", self.inlines(&n.children)),
            Node::InlineCode(c) => format!("#raw({});", lit(&c.value)),
            Node::Break(_) => "#linebreak();".into(),
            Node::Link(link) => format!("#link({})[{}];", lit(&link.url), self.inlines(&link.children)),
            Node::LinkReference(r) => match self.defs.get(&r.identifier.to_lowercase()).cloned() {
                Some((url, _)) => format!("#link({})[{}];", lit(&url), self.inlines(&r.children)),
                None => self.inlines(&r.children),
            },
            Node::Image(img) => self.image(&img.url.clone(), &img.alt.clone()),
            Node::ImageReference(r) => match self.defs.get(&r.identifier.to_lowercase()).cloned() {
                Some((url, _)) => self.image(&url, &r.alt.clone()),
                None => format!("#emph[#{};];", lit(&r.alt)),
            },
            Node::InlineMath(m) => match assets::math(&m.value, false, &self.ink.clone()) {
                Some(picture) => {
                    let name = self.file(&picture);
                    format!(
                        "#box(baseline: {:.3}em, image({}, height: {:.3}em));",
                        picture.depth,
                        lit(&name),
                        picture.height
                    )
                }
                None => format!("#raw({});", lit(&format!("${}$", m.value))),
            },
            Node::FootnoteReference(r) => {
                let children = self.notes.get(&r.identifier.to_lowercase()).cloned().unwrap_or_default();
                format!("#footnote[{}];", self.blocks(&children))
            }
            Node::Html(html) => match note_core::html::parse_tag(&html.value) {
                Some((element, false)) if element.tag == "br" => "#linebreak();".into(),
                Some((element, false)) if element.tag == "img" => self.html_image(&element),
                _ => String::new(),
            },
            other => match other.children() {
                Some(children) => {
                    let children = children.clone();
                    self.inlines(&children)
                }
                None => String::new(),
            },
        }
    }

    /// HTML (a block of it, or an element's children) as Typst blocks.
    fn html_blocks(&mut self, nodes: &[note_core::html::Node], align: Option<&str>) -> String {
        use note_core::html::{Node as H, is_block};
        let mut parts = Vec::new();
        let mut run: Vec<&H> = Vec::new();
        let flush = |this: &mut Self, run: &mut Vec<&H>, parts: &mut Vec<String>| {
            // White space around a line is not part of it.
            let blank = |n: &&H| matches!(n, H::Text(t) if t.trim().is_empty());
            let start = run.iter().position(|n| !blank(n)).unwrap_or(run.len());
            let end = run.iter().rposition(|n| !blank(n)).map_or(start, |e| e + 1);
            let text = run[start..end].iter().map(|n| this.html_inline(n)).collect::<String>();
            run.clear();
            if !text.trim().is_empty() {
                parts.push(match align {
                    Some(a @ ("center" | "right")) => format!("#align({a})[{text}];"),
                    _ => text,
                });
            }
        };
        for node in nodes {
            match node {
                H::Element(e) if is_block(&e.tag) || note_core::html::is_media(&e.tag) => {
                    flush(self, &mut run, &mut parts);
                    let block = self.html_block(e, align);
                    if !block.is_empty() {
                        parts.push(block);
                    }
                }
                H::Comment(_) => {}
                other => run.push(other),
            }
        }
        flush(self, &mut run, &mut parts);
        parts.join("\n\n")
    }

    fn html_block(&mut self, e: &note_core::html::Element, align: Option<&str>) -> String {
        use note_core::html::Node as H;
        let align = e.align().or(align);
        let inner = |this: &mut Self| this.html_blocks(&e.children, align);
        match e.tag.as_str() {
            "hr" => "#line(length: 100%, stroke: 0.5pt + rgb(\"#d1d9e0\"));".into(),
            h @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                let level = h[1..].parse::<u8>().unwrap_or(1);
                let text = e.children.iter().map(|n| self.html_inline(n)).collect::<String>();
                let heading = format!("#heading(level: {level})[{}];", text.trim());
                match align {
                    Some(a @ ("center" | "right")) => format!("#align({a})[{heading}];"),
                    _ => heading,
                }
            }
            "ul" | "ol" => {
                let items: Vec<String> = e
                    .children
                    .iter()
                    .filter_map(|n| match n {
                        H::Element(li) if li.tag == "li" => Some(format!("[{}]", self.html_blocks(&li.children, None))),
                        _ => None,
                    })
                    .collect();
                let func = if e.tag == "ol" { "enum" } else { "list" };
                format!("#{func}({});", items.join(", "))
            }
            "table" => self.html_table(e),
            "details" => {
                let mut out = String::new();
                for child in &e.children {
                    match child {
                        H::Element(summary) if summary.tag == "summary" => {
                            let text = summary.children.iter().map(|n| self.html_inline(n)).collect::<String>();
                            out.push_str(&format!("#strong[{}];\n\n", text.trim()));
                        }
                        H::Element(block) if note_core::html::is_block(&block.tag) => {
                            out.push_str(&self.html_block(block, None));
                            out.push_str("\n\n");
                        }
                        other => out.push_str(&self.html_inline(other)),
                    }
                }
                out
            }
            "blockquote" => format!("#quote(block: true)[{}];", inner(self)),
            "pre" => {
                let text = e.text();
                format!("#raw(block: true, {});", lit(&text))
            }
            "script" | "style" | "head" | "title" | "template" => String::new(),
            // Paper can't play it: a link to it.
            tag if note_core::html::is_media(tag) => match note_core::html::media_source(e) {
                Some(src) => {
                    let link = note_core::html::media_link(&src);
                    let text = lit(&link);
                    format!("#par[▶ #link({text})[#{text};]];")
                }
                None => String::new(),
            },
            _ => inner(self),
        }
    }

    fn html_table(&mut self, e: &note_core::html::Element) -> String {
        use note_core::html::Node as H;
        fn rows<'a>(nodes: &'a [H], out: &mut Vec<&'a note_core::html::Element>) {
            for node in nodes {
                if let H::Element(e) = node {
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
        let columns = list
            .iter()
            .map(|r| r.children.iter().filter(|n| matches!(n, H::Element(c) if c.tag == "td" || c.tag == "th")).count())
            .max()
            .unwrap_or(1)
            .max(1);
        let mut cells = Vec::new();
        for row in list {
            let mut count = 0;
            for cell in &row.children {
                let H::Element(cell) = cell else { continue };
                if cell.tag != "td" && cell.tag != "th" {
                    continue;
                }
                count += 1;
                let mut body = self.html_blocks(&html_breakable(&cell.children), cell.align());
                if cell.tag == "th" {
                    body = format!("#strong[{body}];");
                }
                cells.push(format!("[{body}]"));
            }
            for _ in count..columns {
                cells.push("[]".into());
            }
        }
        format!("#table(columns: {columns}, {});", cells.join(", "))
    }

    fn html_inline(&mut self, node: &note_core::html::Node) -> String {
        use note_core::html::Node as H;
        match node {
            H::Text(text) => {
                let text = note_core::html::collapse_spaces(text);
                if text.is_empty() { String::new() } else { format!("#{};", lit(&text)) }
            }
            H::Comment(_) => String::new(),
            H::Element(e) => match e.tag.as_str() {
                "br" => "#linebreak();".into(),
                "img" => self.html_image(e),
                "a" => {
                    let inner = e.children.iter().map(|n| self.html_inline(n)).collect::<String>();
                    match e.attr("href") {
                        Some(href) => format!("#link({})[{inner}];", lit(href)),
                        None => inner,
                    }
                }
                "script" | "style" | "template" => String::new(),
                tag => {
                    let inner = e.children.iter().map(|n| self.html_inline(n)).collect::<String>();
                    match inline_wrapper(tag) {
                        Some(wrap) => wrap(&inner),
                        None => inner,
                    }
                }
            },
        }
    }

    /// An `<img>`, at its `width` / `height` (pixels, as in a browser, or
    /// percent), never wider than the text.
    fn html_image(&mut self, e: &note_core::html::Element) -> String {
        let Some(src) = e.attr("src").or_else(|| e.attr("data-src")) else { return String::new() };
        let alt = e.attr("alt").unwrap_or("");
        match assets::load_image(src, self.options.base_dir.as_deref(), &self.downloads) {
            Some(picture) => {
                let name = self.file(&picture);
                let size = |value: Option<&str>| -> Option<String> {
                    let value = value?.trim();
                    if let Some(p) = value.strip_suffix('%') {
                        return p.trim().parse::<f32>().ok().map(|p| format!("{p}%"));
                    }
                    value.trim_end_matches("px").trim().parse::<f32>().ok().map(|px| format!("{:.1}pt", (px * 0.75).min(self.text_width)))
                };
                let dims = match (size(e.attr("width")), size(e.attr("height"))) {
                    (Some(w), _) => format!("width: {w}"),
                    (None, Some(h)) => format!("height: {h}"),
                    (None, None) => format!("width: {:.1}pt", (picture.width * 0.75).min(self.text_width)),
                };
                format!("#box(image({}, {dims}, alt: {}));", lit(&name), lit(alt))
            }
            None => format!("#emph[#{};];", lit(if alt.is_empty() { src } else { alt })),
        }
    }

    fn image(&mut self, url: &str, alt: &str) -> String {
        match assets::load_image(url, self.options.base_dir.as_deref(), &self.downloads) {
            Some(picture) => {
                let name = self.file(&picture);
                let (alt, size) = image_size(alt);
                let natural = picture.width * 0.75;
                let width_pt = match size {
                    Some(ImageSize::Width(w)) => w,
                    Some(ImageSize::Height(h)) if picture.height > 0. => h * picture.width / picture.height,
                    _ => natural,
                }
                .min(self.text_width);
                format!("#box(image({}, width: {width_pt:.1}pt, alt: {}));", lit(&name), lit(&alt))
            }
            None => format!("#emph[#{};];", lit(if alt.is_empty() { url } else { alt })),
        }
    }
}

enum ImageSize {
    Width(f32),
    Height(f32),
}

/// Marp's size keywords in an image's alt text (`w:300px`, `height:200`),
/// in pt; returns the alt text without them.
fn image_size(alt: &str) -> (String, Option<ImageSize>) {
    let mut size = None;
    let mut rest = Vec::new();
    for word in alt.split_whitespace() {
        let parsed = word.split_once(':').and_then(|(key, value)| {
            let px: f32 = value.trim_end_matches("px").parse().ok()?;
            match key {
                "w" | "width" => Some(ImageSize::Width(px * 0.75)),
                "h" | "height" => Some(ImageSize::Height(px * 0.75)),
                _ => None,
            }
        });
        match parsed {
            Some(s) => size = Some(s),
            None => rest.push(word),
        }
    }
    (rest.join(" "), size)
}

fn rgb(hex: &str) -> String {
    format!("rgb({})", lit(hex))
}

/// A task's checkbox, drawn: few fonts have ☐ and ☑ (none on iOS), and a
/// missing glyph prints as a box with a question mark. In the text's color,
/// so it follows quotes and slide themes; a checked one is tinted and ticked.
fn checkbox(checked: bool) -> &'static str {
    if checked {
        r#"#context box(width: 0.76em, height: 0.76em, baseline: 0.03em, radius: 0.14em, stroke: 0.06em + text.fill, fill: text.fill.transparentize(85%), place(curve(stroke: (paint: text.fill, thickness: 0.09em, cap: "round", join: "round"), curve.move((0.18em, 0.39em)), curve.line((0.33em, 0.54em)), curve.line((0.59em, 0.22em)))));"#
    } else {
        "#context box(width: 0.76em, height: 0.76em, baseline: 0.03em, radius: 0.14em, stroke: 0.06em + text.fill);"
    }
}

/// How an inline HTML tag wraps the Typst markup inside it.
fn inline_wrapper(tag: &str) -> Option<fn(&str) -> String> {
    Some(match tag {
        "mark" => highlight,
        "b" | "strong" => |m| format!("#strong[{m}];"),
        "i" | "em" | "cite" | "var" => |m| format!("#emph[{m}];"),
        "u" | "ins" => |m| format!("#underline[{m}];"),
        "s" | "del" | "strike" => |m| format!("#strike[{m}];"),
        "sub" => |m| format!("#sub[{m}];"),
        "sup" => |m| format!("#super[{m}];"),
        "small" => |m| format!("#text(size: 0.85em)[{m}];"),
        "kbd" | "code" | "samp" | "tt" => {
            |m| format!("#box(fill: luma(240), stroke: 0.5pt + luma(200), inset: (x: 3pt), outset: (y: 2pt), radius: 2pt)[{m}];")
        }
        "span" | "font" | "abbr" => |m| m.to_string(),
        _ => return None,
    })
}

/// Typst markup on a highlighter background.
fn highlight(markup: &str) -> String {
    format!("#highlight(fill: rgb(\"#fff3a3\"))[{markup}];")
}

/// Text with Typora's `==highlight==` spans as Typst highlights.
fn highlighted(text: &str) -> String {
    let mut out = String::new();
    for (piece, marked) in highlight_spans(text) {
        let piece = format!("#{};", lit(piece));
        out.push_str(&if marked { highlight(&piece) } else { piece });
    }
    out
}

/// Table cell content with places to break long words: an address or a
/// path has no spaces, and Typst would let it run over the next column.
/// A zero-width space goes after `@ . / _ -` in words of 16 letters or more.
fn breakable(nodes: &[Node]) -> Vec<Node> {
    nodes
        .iter()
        .map(|node| {
            let mut node = node.clone();
            match &mut node {
                Node::Text(t) => t.value = break_long_words(&t.value),
                Node::InlineCode(c) => c.value = break_long_words(&c.value),
                other => {
                    if let Some(children) = other.children_mut() {
                        *children = breakable(children);
                    }
                }
            }
            node
        })
        .collect()
}

fn break_long_words(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if word.chars().count() < 16 {
            out.push_str(word);
            continue;
        }
        for c in word.chars() {
            out.push(c);
            if matches!(c, '@' | '.' | '/' | '_' | '-' | '?' | '&' | '=') {
                out.push('\u{200B}');
            }
        }
    }
    out
}

/// [`breakable`] for the cells of an HTML table.
fn html_breakable(nodes: &[note_core::html::Node]) -> Vec<note_core::html::Node> {
    use note_core::html::Node as H;
    nodes
        .iter()
        .map(|node| match node {
            H::Text(text) => H::Text(break_long_words(text)),
            H::Element(e) => {
                let mut e = e.clone();
                e.children = html_breakable(&e.children);
                H::Element(e)
            }
            other => other.clone(),
        })
        .collect()
}
