//! Word (.docx): real Word styles (Heading 1–6, Quote, Code), real Word
//! lists (each list restarts its numbering), hyperlinks, footnotes, tables
//! and pictures. Diagrams and math are embedded as PNG (Word's SVG support
//! is patchy across versions).

use std::collections::HashMap;

use docx_rs::*;
use markdown::mdast::{AlignKind, Node};

use crate::assets::{self, Downloads, Picture};
use crate::{Options, definitions, footnotes, highlight_spans, image_urls, is_toc, mark_tag, parse, plain_text};

/// Text width on an A4 page with 2.5 cm margins, in EMU.
const MAX_WIDTH_EMU: u32 = 5_760_000;
const EMU_PER_PX: f32 = 9525.;
const EMU_PER_PT: f32 = 12700.;
const BODY_PT: f32 = 11.;
// Docx::new() brings its own abstract numbering 1; keep clear of it.
const BULLET: usize = 100;
const DECIMAL: usize = 101;

#[derive(Clone, Copy, Default)]
struct Fmt {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
    mark: bool,
}

enum Inline {
    Run(Run),
    Link(Hyperlink),
}

struct Writer<'a> {
    docx: Docx,
    options: &'a Options,
    defs: HashMap<String, (String, Option<String>)>,
    notes: HashMap<String, Vec<Node>>,
    next_numbering: usize,
    mono: String,
    downloads: Downloads,
    /// Every heading's level and text, in order, for `[TOC]`.
    headings: Vec<(u8, String)>,
    /// Headings written so far (each is bookmarked `_Toc<n>`).
    heading_count: usize,
}

pub fn to_docx(markdown: &str, options: &Options) -> Result<Vec<u8>, String> {
    let root = parse(markdown);
    // Arial is on every Mac and PC that opens the file; Consolas comes
    // with Windows and with Office on a Mac.
    let font = options.font_family.clone().unwrap_or_else(|| "Arial".into());
    let mono = options
        .mono_font_family
        .clone()
        .unwrap_or_else(|| if cfg!(target_os = "macos") { "Menlo" } else { "Consolas" }.into());
    let mut writer = Writer {
        docx: base_document(&font, &mono),
        options,
        defs: definitions(&root),
        notes: footnotes(&root),
        next_numbering: 10,
        mono,
        downloads: Downloads::fetch(image_urls(&root)),
        headings: headings(&root),
        heading_count: 0,
    };
    for node in root.children().into_iter().flatten() {
        writer.block(node, 0, false);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    writer.docx.build().pack(&mut out).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

fn base_document(font: &str, mono: &str) -> Docx {
    let fonts = |f: &str| RunFonts::new().ascii(f).hi_ansi(f).east_asia(f).cs(f);
    let heading = |level: usize, size: usize| {
        Style::new(format!("Heading{level}"), StyleType::Paragraph)
            .name(format!("Heading {level}"))
            .based_on("Normal")
            .next("Normal")
            .bold()
            .size(size)
            .outline_lvl(level - 1)
    };
    let mut docx = Docx::new()
        .default_fonts(fonts(font))
        .default_size((BODY_PT * 2.) as usize)
        .page_size(11_906, 16_838)
        .page_margin(PageMargin::new().top(1418).bottom(1418).left(1418).right(1418));
    for (level, size) in [(1, 40), (2, 32), (3, 28), (4, 24), (5, 22), (6, 22)] {
        docx = docx.add_style(heading(level, size));
    }
    docx = docx
        .add_style(
            Style::new("Quote", StyleType::Paragraph)
                .name("Quote")
                .based_on("Normal")
                .italic()
                .color("59636E")
                .indent(Some(567), None, None, None),
        )
        .add_style(
            Style::new("Code", StyleType::Paragraph)
                .name("Code")
                .based_on("Normal")
                .fonts(fonts(mono))
                .size(19)
                .shading(Shading::new().shd_type(ShdType::Clear).fill("F6F8FA")),
        );
    let level = |kind: usize, i: usize| {
        let (format, text) = if kind == BULLET {
            ("bullet", ["•", "◦", "▪"][i % 3].to_string())
        } else {
            ("decimal", format!("%{}.", i + 1))
        };
        Level::new(i, Start::new(1), NumberFormat::new(format), LevelText::new(text), LevelJc::new("left"))
            .indent(Some(360 * (i as i32 + 1)), Some(SpecialIndentType::Hanging(360)), None, None)
    };
    for kind in [BULLET, DECIMAL] {
        let mut abstract_numbering = AbstractNumbering::new(kind);
        for i in 0..9 {
            abstract_numbering = abstract_numbering.add_level(level(kind, i));
        }
        docx = docx.add_abstract_numbering(abstract_numbering);
    }
    docx
}

impl Writer<'_> {
    fn paragraph(&mut self, p: Paragraph) {
        self.docx = std::mem::take(&mut self.docx).add_paragraph(p);
    }

    fn block(&mut self, node: &Node, quote: usize, in_list: bool) {
        let _ = in_list;
        match node {
            Node::Heading(h) => {
                let n = self.heading_count;
                self.heading_count += 1;
                let p = Paragraph::new()
                    .style(&format!("Heading{}", h.depth.clamp(1, 6)))
                    .add_bookmark_start(n, bookmark(n));
                let p = self.inlines_into(p, &h.children).add_bookmark_end(n);
                self.paragraph(p);
            }
            Node::Paragraph(p) if is_toc(p) => self.toc(),
            Node::Paragraph(p) => {
                let base = if quote > 0 { Paragraph::new().style("Quote") } else { Paragraph::new() };
                let lone_picture = matches!(p.children.as_slice(), [Node::Image(_)] | [Node::ImageReference(_)]);
                let base = if lone_picture { base.align(AlignmentType::Center) } else { base };
                let para = self.inlines_into(base, &p.children);
                self.paragraph(para);
            }
            Node::Blockquote(b) => match crate::alert(&b.children) {
                // A GitHub alert: its title in bold, then its blocks.
                Some((kind, children)) => {
                    use markdown::mdast::{Paragraph, Strong, Text};
                    let title = Node::Paragraph(Paragraph {
                        children: vec![Node::Strong(Strong {
                            children: vec![Node::Text(Text { value: crate::alert_title(kind).into(), position: None })],
                            position: None,
                        })],
                        position: None,
                    });
                    self.block(&title, quote + 1, false);
                    for child in &children {
                        self.block(child, quote + 1, false);
                    }
                }
                None => {
                    for child in &b.children {
                        self.block(child, quote + 1, false);
                    }
                }
            },
            Node::List(_) => self.list(node, 0, quote),
            Node::Code(code) => match code.lang.as_deref() {
                Some("mermaid") => {
                    let picture = assets::mermaid(&code.value, false);
                    self.picture_paragraph(picture, &code.value, false);
                }
                Some("math") => {
                    let picture = assets::math(&code.value, true, assets::BLACK);
                    self.picture_paragraph(picture, &code.value, true);
                }
                _ => {
                    let mut p = Paragraph::new().style("Code");
                    for (i, line) in code.value.split('\n').enumerate() {
                        let mut run = Run::new();
                        if i > 0 {
                            run = run.add_break(BreakType::TextWrapping);
                        }
                        p = p.add_run(run.add_text(line));
                    }
                    self.paragraph(p);
                }
            },
            Node::Math(math) => {
                let picture = assets::math(&math.value, true, assets::BLACK);
                self.picture_paragraph(picture, &math.value, true);
            }
            Node::Table(table) => self.table(table),
            Node::ThematicBreak(_) => {
                let p = Paragraph::new()
                    .align(AlignmentType::Center)
                    .add_run(Run::new().add_text("* * *").color("8C959F"));
                self.paragraph(p);
            }
            Node::Html(html) => {
                // Video, audio and embedded pages: a link to each.
                let media = media_links(&note_core::html::parse(&html.value));
                if !media.is_empty() {
                    for url in media {
                        let link = Hyperlink::new(&url, HyperlinkType::External)
                            .add_run(Run::new().add_text(url.as_str()).color("0563C1").underline("single"));
                        self.paragraph(Paragraph::new().add_run(Run::new().add_text("▶ ")).add_hyperlink(link));
                    }
                    return;
                }
                let text = strip_tags(&html.value);
                if !text.trim().is_empty() {
                    let p = Paragraph::new().add_run(Run::new().add_text(text.trim()));
                    self.paragraph(p);
                }
            }
            Node::Yaml(_) | Node::Toml(_) | Node::Definition(_) | Node::FootnoteDefinition(_) => {}
            other => {
                for child in other.children().into_iter().flatten() {
                    self.block(child, quote, false);
                }
            }
        }
    }

    fn list(&mut self, node: &Node, depth: usize, quote: usize) {
        let Node::List(list) = node else { return };
        let kind = if list.ordered { DECIMAL } else { BULLET };
        let id = self.next_numbering;
        self.next_numbering += 1;
        let mut numbering = Numbering::new(id, kind);
        if let Some(start) = list.start.filter(|s| *s != 1 && list.ordered) {
            numbering = numbering.add_override(LevelOverride::new(depth).start(start as usize));
        }
        self.docx = std::mem::take(&mut self.docx).add_numbering(numbering);
        for item in &list.children {
            let Node::ListItem(item) = item else { continue };
            let mut first = true;
            for child in &item.children {
                match child {
                    Node::List(_) => self.list(child, depth + 1, quote),
                    Node::Paragraph(p) if first => {
                        first = false;
                        let mut para = Paragraph::new().numbering(NumberingId::new(id), IndentLevel::new(depth));
                        if quote > 0 {
                            para = para.style("Quote");
                        }
                        if let Some(checked) = item.checked {
                            para = para.add_run(Run::new().add_text(if checked { "☑ " } else { "☐ " }));
                        }
                        let para = self.inlines_into(para, &p.children);
                        self.paragraph(para);
                    }
                    Node::Paragraph(p) => {
                        let indent = 360 * (depth as i32 + 1);
                        let para = self.inlines_into(Paragraph::new().indent(Some(indent), None, None, None), &p.children);
                        self.paragraph(para);
                    }
                    other => {
                        first = false;
                        self.block(other, quote, true);
                    }
                }
            }
        }
    }

    /// Typora's `[TOC]`: a Word table-of-contents field. Its cached result
    /// lists the headings (linked, without page numbers) for apps that do
    /// not update fields; Word offers to update it, adding page numbers.
    fn toc(&mut self) {
        if self.headings.is_empty() {
            return;
        }
        let top = self.headings.iter().map(|(level, _)| *level).min().unwrap_or(1);
        let count = self.headings.len();
        let entries = self.headings.clone();
        for (i, (level, text)) in entries.into_iter().enumerate() {
            let indent = 360 * (level - top) as i32;
            let mut p = Paragraph::new().indent(Some(indent), None, None, None);
            if i == 0 {
                p = p.add_run(
                    Run::new()
                        .add_field_char(FieldCharType::Begin, true)
                        .add_instr_text(InstrText::TOC(InstrToC::new().heading_styles_range(1, 6).hyperlink()))
                        .add_field_char(FieldCharType::Separate, false),
                );
            }
            p = p.add_hyperlink(
                Hyperlink::new(bookmark(i), HyperlinkType::Anchor).add_run(Run::new().add_text(text).color("0563C1")),
            );
            if i + 1 == count {
                p = p.add_run(Run::new().add_field_char(FieldCharType::End, false));
            }
            self.paragraph(p);
        }
    }

    fn table(&mut self, table: &markdown::mdast::Table) {
        let mut rows = Vec::new();
        for (r, row) in table.children.iter().enumerate() {
            let Node::TableRow(row) = row else { continue };
            let mut cells = Vec::new();
            for (c, cell) in row.children.iter().enumerate() {
                let Node::TableCell(cell) = cell else { continue };
                let align = match table.align.get(c) {
                    Some(AlignKind::Center) => AlignmentType::Center,
                    Some(AlignKind::Right) => AlignmentType::Right,
                    _ => AlignmentType::Left,
                };
                let fmt = Fmt { bold: r == 0, ..Default::default() };
                let mut p = Paragraph::new().align(align);
                for inline in self.inlines(&cell.children, fmt) {
                    p = match inline {
                        Inline::Run(run) => p.add_run(run),
                        Inline::Link(link) => p.add_hyperlink(link),
                    };
                }
                let mut cell = TableCell::new().add_paragraph(p);
                if r == 0 {
                    cell = cell.shading(Shading::new().shd_type(ShdType::Clear).fill("F6F8FA"));
                }
                cells.push(cell);
            }
            rows.push(TableRow::new(cells));
        }
        self.docx = std::mem::take(&mut self.docx).add_table(Table::new(rows));
        // Word glues a following paragraph to the table; leave a gap.
        self.paragraph(Paragraph::new());
    }

    fn picture_paragraph(&mut self, picture: Option<Picture>, fallback: &str, math: bool) {
        let run = match picture.and_then(|p| self.picture_run(&p, math)) {
            Some(run) => run,
            None => Run::new().add_text(fallback).fonts(RunFonts::new().ascii(&self.mono)),
        };
        self.paragraph(Paragraph::new().align(AlignmentType::Center).add_run(run));
    }

    /// A run holding a picture, sized for the page.
    fn picture_run(&self, picture: &Picture, math: bool) -> Option<Run> {
        let (w_emu, h_emu, px_width) = if math {
            let em = BODY_PT * EMU_PER_PT;
            (picture.width * em, picture.height * em, (picture.width * BODY_PT * 4.).max(8.) as u32)
        } else {
            (picture.width * EMU_PER_PX, picture.height * EMU_PER_PX, (picture.width * 2.).max(8.) as u32)
        };
        let scale = (MAX_WIDTH_EMU as f32 / w_emu.max(1.)).min(1.);
        let (png, pw, ph) = assets::to_png(picture, px_width)?;
        let pic = Pic::new_with_dimensions(png, pw, ph).size((w_emu * scale) as u32, (h_emu * scale) as u32);
        Some(Run::new().add_image(pic))
    }

    fn inlines_into(&mut self, mut p: Paragraph, nodes: &[Node]) -> Paragraph {
        for inline in self.inlines(nodes, Fmt::default()) {
            p = match inline {
                Inline::Run(run) => p.add_run(run),
                Inline::Link(link) => p.add_hyperlink(link),
            };
        }
        p
    }

    fn run(&self, text: &str, fmt: Fmt) -> Run {
        let mut run = Run::new().add_text(text);
        if fmt.bold {
            run = run.bold();
        }
        if fmt.italic {
            run = run.italic();
        }
        if fmt.strike {
            run = run.strike();
        }
        if fmt.code {
            run = run
                .fonts(RunFonts::new().ascii(&self.mono).hi_ansi(&self.mono).cs(&self.mono))
                .shading(Shading::new().shd_type(ShdType::Clear).fill("EFF1F3"));
        }
        if fmt.link {
            run = run.color("0563C1").underline("single");
        }
        if fmt.mark {
            run = run.highlight("yellow");
        }
        run
    }

    fn inlines(&self, nodes: &[Node], fmt: Fmt) -> Vec<Inline> {
        let mut out = Vec::new();
        // `<mark>…</mark>` written as inline HTML highlights what is between.
        let mut marked = false;
        for node in nodes {
            if let Node::Html(html) = node
                && let Some(open) = mark_tag(&html.value)
            {
                marked = open;
                continue;
            }
            self.inline(node, Fmt { mark: fmt.mark || marked, ..fmt }, &mut out);
        }
        out
    }

    fn inline(&self, node: &Node, fmt: Fmt, out: &mut Vec<Inline>) {
        match node {
            Node::Text(t) => {
                let text = t.value.replace('\n', " ");
                for (piece, marked) in highlight_spans(&text) {
                    out.push(Inline::Run(self.run(piece, Fmt { mark: fmt.mark || marked, ..fmt })));
                }
            }
            Node::Strong(n) => n.children.iter().for_each(|c| self.inline(c, Fmt { bold: true, ..fmt }, out)),
            Node::Emphasis(n) => n.children.iter().for_each(|c| self.inline(c, Fmt { italic: true, ..fmt }, out)),
            Node::Delete(n) => n.children.iter().for_each(|c| self.inline(c, Fmt { strike: true, ..fmt }, out)),
            Node::InlineCode(c) => out.push(Inline::Run(self.run(&c.value, Fmt { code: true, ..fmt }))),
            Node::Break(_) => out.push(Inline::Run(Run::new().add_break(BreakType::TextWrapping))),
            Node::Link(link) => self.link(&link.url, &link.children, fmt, out),
            Node::LinkReference(r) => match self.defs.get(&r.identifier.to_lowercase()) {
                Some((url, _)) => self.link(&url.clone(), &r.children, fmt, out),
                None => r.children.iter().for_each(|c| self.inline(c, fmt, out)),
            },
            Node::Image(img) => self.image(&img.url, &img.alt, fmt, out),
            Node::ImageReference(r) => match self.defs.get(&r.identifier.to_lowercase()) {
                Some((url, _)) => self.image(&url.clone(), &r.alt, fmt, out),
                None => out.push(Inline::Run(self.run(&r.alt, fmt))),
            },
            Node::InlineMath(m) => match assets::math(&m.value, false, assets::BLACK).and_then(|p| self.picture_run(&p, true)) {
                Some(run) => out.push(Inline::Run(run)),
                None => out.push(Inline::Run(self.run(&format!("${}$", m.value), Fmt { code: true, ..fmt }))),
            },
            Node::FootnoteReference(r) => {
                let mut note = Footnote::new();
                for child in self.notes.get(&r.identifier.to_lowercase()).into_iter().flatten() {
                    if let Some(children) = child.children() {
                        let mut p = Paragraph::new();
                        for inline in self.inlines(children, Fmt::default()) {
                            p = match inline {
                                Inline::Run(run) => p.add_run(run),
                                Inline::Link(link) => p.add_hyperlink(link),
                            };
                        }
                        note = note.add_content(p);
                    }
                }
                out.push(Inline::Run(Run::new().add_footnote_reference(note)));
            }
            Node::Html(html) => {
                if html.value.to_ascii_lowercase().starts_with("<br") {
                    out.push(Inline::Run(Run::new().add_break(BreakType::TextWrapping)));
                }
            }
            other => {
                for child in other.children().into_iter().flatten() {
                    self.inline(child, fmt, out);
                }
            }
        }
    }

    fn link(&self, url: &str, children: &[Node], fmt: Fmt, out: &mut Vec<Inline>) {
        let mut link = Hyperlink::new(url, HyperlinkType::External);
        for inline in self.inlines(children, Fmt { link: true, ..fmt }) {
            if let Inline::Run(run) = inline {
                link = link.add_run(run);
            }
        }
        out.push(Inline::Link(link));
    }

    fn image(&self, url: &str, alt: &str, fmt: Fmt, out: &mut Vec<Inline>) {
        let picture = assets::load_image(url, self.options.base_dir.as_deref(), &self.downloads);
        match picture.and_then(|p| self.picture_run(&p, false)) {
            Some(run) => out.push(Inline::Run(run)),
            None => out.push(Inline::Run(self.run(if alt.is_empty() { url } else { alt }, Fmt { italic: true, ..fmt }))),
        }
    }
}

fn bookmark(n: usize) -> String {
    format!("_Toc{n}")
}

/// Headings in the order `Writer::block` meets them.
fn headings(root: &Node) -> Vec<(u8, String)> {
    fn walk(node: &Node, out: &mut Vec<(u8, String)>) {
        match node {
            Node::Heading(h) => out.push((h.depth.clamp(1, 6), plain_text(&h.children))),
            Node::FootnoteDefinition(_) => {}
            other => other.children().into_iter().flatten().for_each(|c| walk(c, out)),
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// The pages to open for the media elements in `nodes`, in order.
fn media_links(nodes: &[note_core::html::Node]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        if let note_core::html::Node::Element(e) = node {
            if note_core::html::is_media(&e.tag) {
                if let Some(src) = note_core::html::media_source(e) {
                    out.push(note_core::html::media_link(&src));
                }
            } else {
                out.extend(media_links(&e.children));
            }
        }
    }
    out
}
