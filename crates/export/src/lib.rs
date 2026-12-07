//! Export a Markdown document to HTML, Word (DOCX) or PDF, or lay it out
//! as slides.
//!
//! All three walk the same Markdown tree (GFM, math, front matter). Local
//! images resolve against the document's folder; Mermaid diagrams and math
//! are rendered with `note-render` (SVG for HTML and PDF, PNG for Word).
//! Web images are downloaded (in parallel, with a timeout) so every format
//! carries them; one that cannot be fetched falls back to its alt text
//! (HTML keeps the link).

mod assets;
mod docx;
mod html;
pub mod pandoc;
pub mod pdf;
pub mod slides;

use std::path::PathBuf;

pub use docx::to_docx;
pub use html::to_html;
pub use pdf::to_pdf;

/// What every exporter needs besides the Markdown.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Folder of the document, for relative image paths.
    pub base_dir: Option<PathBuf>,
    /// Document title (HTML `<title>`, PDF metadata).
    pub title: String,
    /// Text font family; `None` uses a sensible default.
    pub font_family: Option<String>,
    /// Code font family; `None` uses a sensible default.
    pub mono_font_family: Option<String>,
    /// Slides only: how they look unless the document says otherwise.
    pub slides: note_core::settings::SlideSettings,
}

/// Parse with the editor's Markdown flavor.
fn parse(markdown: &str) -> markdown::mdast::Node {
    markdown::to_mdast(markdown, &note_core::blocks::parse_options())
        .unwrap_or_else(|_| markdown::mdast::Node::Root(markdown::mdast::Root { children: vec![], position: None }))
}

/// Link and image reference definitions (`[id]: url "title"`).
fn definitions(root: &markdown::mdast::Node) -> std::collections::HashMap<String, (String, Option<String>)> {
    let mut defs = std::collections::HashMap::new();
    if let Some(children) = root.children() {
        for node in children {
            if let markdown::mdast::Node::Definition(d) = node {
                defs.insert(d.identifier.to_lowercase(), (d.url.clone(), d.title.clone()));
            }
        }
    }
    defs
}

/// Every image the document refers to, inline or by reference.
fn image_urls(root: &markdown::mdast::Node) -> Vec<String> {
    use markdown::mdast::Node;
    fn walk(node: &Node, defs: &std::collections::HashMap<String, (String, Option<String>)>, out: &mut Vec<String>) {
        match node {
            Node::Image(img) => out.push(img.url.clone()),
            Node::ImageReference(r) => {
                if let Some((url, _)) = defs.get(&r.identifier.to_lowercase()) {
                    out.push(url.clone());
                }
            }
            _ => {}
        }
        for child in node.children().into_iter().flatten() {
            walk(child, defs, out);
        }
    }
    let defs = definitions(root);
    let mut out = Vec::new();
    walk(root, &defs, &mut out);
    out
}

/// Text split into Typora's `==highlight==` spans: `(piece, highlighted)`.
/// Only balanced pairs count; otherwise the text is one plain piece.
fn highlight_spans(text: &str) -> Vec<(&str, bool)> {
    let parts: Vec<&str> = text.split("==").collect();
    if parts.len() < 3 || parts.len() % 2 == 0 {
        return vec![(text, false)];
    }
    parts
        .into_iter()
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| (part, i % 2 == 1))
        .collect()
}

/// `<mark>` / `</mark>` written as inline HTML (how the editor saves a
/// highlight): `Some(true)` opens, `Some(false)` closes.
fn mark_tag(html: &str) -> Option<bool> {
    let tag = html.trim().to_ascii_lowercase();
    if tag == "</mark>" {
        Some(false)
    } else if tag.starts_with("<mark") && tag.ends_with('>') && !tag.ends_with("/>") {
        Some(true)
    } else {
        None
    }
}

/// Typora's `[TOC]` paragraph.
fn is_toc(paragraph: &markdown::mdast::Paragraph) -> bool {
    matches!(paragraph.children.as_slice(), [markdown::mdast::Node::Text(t)] if t.value.trim().eq_ignore_ascii_case("[toc]"))
}

/// A heading's text, without formatting.
fn plain_text(nodes: &[markdown::mdast::Node]) -> String {
    use markdown::mdast::Node;
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(&t.value),
            Node::InlineCode(c) => out.push_str(&c.value),
            Node::InlineMath(m) => out.push_str(&m.value),
            Node::Html(_) | Node::FootnoteReference(_) => {}
            other => out.push_str(&plain_text(other.children().map(|c| c.as_slice()).unwrap_or_default())),
        }
    }
    out.replace('\n', " ").trim().to_string()
}

/// A GitHub alert (`> [!NOTE]`): its kind and the quote's blocks without
/// the marker.
fn alert(children: &[markdown::mdast::Node]) -> Option<(&'static str, Vec<markdown::mdast::Node>)> {
    use markdown::mdast::Node;
    let Some(Node::Paragraph(first)) = children.first() else { return None };
    let Some(Node::Text(text)) = first.children.first() else { return None };
    let (kind, len) = note_core::alert::marker(&text.value)?;
    let mut children = children.to_vec();
    if let Some(Node::Paragraph(p)) = children.first_mut() {
        if let Some(Node::Text(t)) = p.children.first_mut() {
            t.value = t.value[len..].trim_start().to_string();
            if t.value.is_empty() {
                p.children.remove(0);
            }
        }
        if p.children.is_empty() {
            children.remove(0);
        }
    }
    Some((kind, children))
}

/// GitHub's title and color for an alert kind.
fn alert_title(kind: &str) -> &'static str {
    match kind {
        "note" => "Note",
        "tip" => "Tip",
        "important" => "Important",
        "warning" => "Warning",
        _ => "Caution",
    }
}

fn alert_color(kind: &str) -> &'static str {
    match kind {
        "note" => "#0969da",
        "tip" => "#1a7f37",
        "important" => "#8250df",
        "warning" => "#9a6700",
        _ => "#cf222e",
    }
}

/// Footnote definitions by identifier.
fn footnotes(root: &markdown::mdast::Node) -> std::collections::HashMap<String, Vec<markdown::mdast::Node>> {
    let mut notes = std::collections::HashMap::new();
    if let Some(children) = root.children() {
        for node in children {
            if let markdown::mdast::Node::FootnoteDefinition(f) = node {
                notes.insert(f.identifier.to_lowercase(), f.children.clone());
            }
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "---\ntitle: t\n---\n\n# Заголовок\n\nТекст **жирный** и $x^2$ и сноска[^1]. Спецсимволы: # * _ ` $ @ < > [ ] \\ \" ' ==метка==\n\n- раз\n  - два\n\n3. три\n4. четыре\n\n- [x] готово\n\n$$\n\\frac{1}{2}\n$$\n\n```mermaid\ngraph TD\n  A --> B\n```\n\n```rust\nfn main() {}\n```\n\n| a | b |\n| :- | -: |\n| 1 | 2 |\n\n[TOC]\n\n[^1]: Сноска.\n";

    fn options() -> Options {
        Options { title: "Тест".into(), ..Default::default() }
    }

    #[test]
    fn html_embeds_rendered_diagrams_and_math() {
        let html = to_html(DOC, &options());
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<title>Тест</title>"));
        assert!(html.contains("class=\"diagram\" src=\"data:image/svg+xml;base64,"), "mermaid rendered");
        assert!(html.contains("class=\"math-display\"") && html.contains("class=\"math-inline\""), "math rendered");
        assert!(!html.contains("language-mermaid"));
        assert!(html.contains("<strong>жирный</strong>"));
        assert!(!html.contains("title: t"), "front matter is not content");
    }

    #[test]
    fn docx_is_a_word_package_with_lists() {
        let bytes = to_docx(DOC, &options()).expect("docx");
        assert!(bytes.starts_with(b"PK"), "a zip");
        let text = String::from_utf8_lossy(&bytes);
        for part in ["word/document.xml", "word/numbering.xml", "word/styles.xml", "word/footnotes.xml"] {
            assert!(text.contains(part), "{part}");
        }
    }

    /// A one-shot HTTP server on localhost serving `body`; returns its URL.
    fn serve(body: Vec<u8>, content_type: &'static str) -> String {
        use std::io::{Read as _, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/picture", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().take(4) {
                let Ok(mut stream) = stream else { continue };
                let mut request = [0u8; 2048];
                let _ = stream.read(&mut request);
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        url
    }

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(w, h, image::Rgb([200, 30, 30]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    fn docx_xml(bytes: &[u8]) -> String {
        use std::io::Read as _;
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
        xml
    }

    #[test]
    fn web_and_data_images_are_embedded() {
        let webp = {
            let mut out = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(3, 2, image::Rgba([0, 0, 255, 255]))
                .write_to(&mut out, image::ImageFormat::WebP)
                .unwrap();
            out.into_inner()
        };
        let png_url = serve(png(4, 3), "image/png");
        let webp_url = serve(webp, "image/webp");
        use base64::Engine as _;
        let data = base64::engine::general_purpose::STANDARD.encode(png(2, 2));
        let doc = format!(
            "![web]({png_url})\n\n![webp]({webp_url})\n\n![data](data:image/png;base64,{data})\n\n![gone](http://127.0.0.1:9/none.png)\n"
        );

        let downloads = assets::Downloads::fetch(image_urls(&parse(&doc)));
        let web = assets::load_image(&png_url, None, &downloads).expect("downloaded");
        assert_eq!((web.width, web.height), (4., 3.));
        let webp = assets::load_image(&webp_url, None, &downloads).expect("webp decoded");
        assert_eq!(webp.kind, assets::Kind::Png, "WebP converted to PNG");
        assert!(assets::load_image("http://127.0.0.1:9/none.png", None, &downloads).is_none());

        let html = to_html(&doc, &options());
        assert_eq!(html.matches("src=\"data:image/png;base64,").count(), 3, "web, webp and data images embedded");
        assert!(html.contains("http://127.0.0.1:9/none.png"), "unreachable image keeps its link");

        let (typst, files) = pdf::to_typst(&doc, &options());
        assert_eq!(files.len(), 3);
        assert!(typst.contains("\"gone\""), "unreachable image falls back to its alt text");

        let xml = docx_xml(&to_docx(&doc, &options()).unwrap());
        assert_eq!(xml.matches("<pic:pic").count(), 3);
    }

    #[test]
    fn toc_and_highlight_in_html_and_docx() {
        let doc = "[TOC]\n\n# Первая глава\n\nТекст ==важно== и <mark>тоже</mark>, `==код==`.\n\n## Раздел [ссылка](https://x.org)\n\n# Первая глава\n";
        let html = to_html(doc, &options());
        assert!(html.contains("<h1 id=\"первая-глава\">") && html.contains("<h1 id=\"первая-глава-1\">"));
        assert!(html.contains("<nav class=\"toc\">"));
        assert!(html.contains("<a href=\"#раздел-ссылка\" style=\"padding-left: 1.2em\">Раздел ссылка</a>"), "{html}");
        assert!(html.contains("<mark>важно</mark>") && html.contains("<mark>тоже</mark>"));
        assert!(html.contains("<code>==код==</code>"), "code untouched");

        let xml = docx_xml(&to_docx(doc, &options()).unwrap());
        assert!(xml.contains("TOC \\o &quot;1-6&quot; \\h"), "a TOC field");
        assert!(xml.contains("w:anchor=\"_Toc2\"") && xml.contains("w:name=\"_Toc2\""), "linked to bookmarks");
        assert_eq!(xml.matches("<w:highlight w:val=\"yellow\" />").count(), 2, "==важно== and <mark>");
    }

    const README: &str = "<p align=\"center\">\n  <img src=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==\" width=\"96\">\n</p>\n\n> [!NOTE]\n> Useful *information*.\n\n> [!WARNING]\n>\n> - a list\n\n> Plain quote.\n\nPress <kbd>Ctrl</kbd>, H<sub>2</sub>O, <b>bold</b>.\n\n<table><tr><th>A</th><th align=\"right\">B</th></tr><tr><td>1</td><td>2</td></tr></table>\n\n<details><summary>More</summary>\n\nInside.\n\n</details>\n\n<!-- note -->\n";

    #[test]
    fn alerts_and_html_in_html_export() {
        let html = to_html(README, &options());
        assert!(html.contains("<div class=\"markdown-alert markdown-alert-note\">\n<p class=\"markdown-alert-title\">Note</p>\n<p>Useful <em>information</em>.</p>"), "{html}");
        assert!(html.contains("markdown-alert-warning"));
        assert!(html.contains("<blockquote>\n<p>Plain quote.</p>"), "a plain quote stays");
        assert!(html.contains("<kbd>Ctrl</kbd>") && html.contains("<table>"));
        assert!(!html.contains("[!NOTE]"));
    }

    #[test]
    fn alerts_and_html_in_pdf() {
        let (typst, files) = pdf::to_typst(README, &options());
        assert!(typst.contains("\"Note\"") && typst.contains("\"Warning\""), "alert titles");
        assert!(!typst.contains("[!NOTE]"));
        assert!(typst.contains("#align(center)[#box(image("), "a centered picture");
        assert!(typst.contains("width: 72.0pt"), "96 px wide");
        assert!(typst.contains("#table(columns: 2,"), "the HTML table");
        assert!(typst.contains("#box(fill: luma(240)"), "<kbd>");
        assert!(typst.contains("#sub[") && typst.contains("#strong[#\"bold\";]"));
        assert!(typst.contains("#strong[#\"More\";]"), "<summary>");
        assert!(!typst.contains("note -->"), "comments aren't printed");
        assert_eq!(files.len(), 1);
        assert!(to_pdf(README, &options()).unwrap().starts_with(b"%PDF"));
        assert!(to_docx(README, &options()).is_ok());
    }

    #[test]
    fn media_becomes_links_on_paper() {
        let doc = "# Media\n\n<iframe src=\"https://www.youtube.com/embed/abc123\"></iframe>\n\n<video controls>\n  <source src=\"clip.mp4\">\n</video>\n";
        let (typst, _) = pdf::to_typst(doc, &options());
        assert!(typst.contains("https://www.youtube.com/watch?v=abc123"), "{typst}");
        assert!(typst.contains("clip.mp4"));
        assert!(to_pdf(doc, &options()).unwrap().starts_with(b"%PDF"));
        let docx = to_docx(doc, &options()).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(docx)).unwrap();
        let mut rels = String::new();
        std::io::Read::read_to_string(&mut zip.by_name("word/_rels/document.xml.rels").unwrap(), &mut rels).unwrap();
        assert!(rels.contains("watch?v=abc123") && rels.contains("clip.mp4"), "{rels}");
    }

    #[test]
    fn long_words_in_table_cells_can_break() {
        let doc = "| User | Plan |\n|---|---|\n| [jane.doe.longname@example.com](mailto:x@y.z) | PRO |\n| short@a.b | PRO |\n";
        let (typst, _) = pdf::to_typst(doc, &options());
        assert!(typst.contains("jane.\u{200B}doe.\u{200B}longname@\u{200B}example.\u{200B}com"), "{typst}");
        assert!(typst.contains("short@a.b"), "short words are left alone");
        assert!(to_pdf(doc, &options()).unwrap().starts_with(b"%PDF"));
        let html = to_html(doc, &options());
        assert!(html.contains("overflow-wrap: anywhere"));
    }

    #[test]
    fn scripts_get_fonts_of_their_own() {
        // Typst's own fallback took iOS's LastResort (boxes) for Chinese,
        // Japanese, Korean and Hindi, and a keyboard font for Thai.
        let font_line = |doc: &str| {
            let (typst, _) = pdf::to_typst(doc, &options());
            typst.lines().find(|l| l.starts_with("#set text(font:")).unwrap().to_string()
        };
        let order = |doc: &str, fonts: &[&str]| {
            let line = font_line(doc);
            let at: Vec<usize> = fonts.iter().map(|f| line.find(&format!("\"{f}\"")).unwrap_or_else(|| panic!("{f} in {line}"))).collect();
            assert!(at.windows(2).all(|w| w[0] < w[1]), "{fonts:?} in this order: {line}");
        };
        order("リリース計画", &["Helvetica Neue", "Hiragino Sans", "Noto Sans TC", "Noto Sans SC", "Apple SD Gothic Neo"]);
        order("发布计划", &["Noto Sans SC", "Noto Sans TC", "Hiragino Sans"]);
        order("發布計畫", &["Noto Sans TC", "Noto Sans SC", "Hiragino Sans"]);
        order("출시 계획 (計劃)", &["Apple SD Gothic Neo", "Noto Sans TC", "Hiragino Sans"]);
        order("लॉन्च योजना और แผนเปิดตัว", &["Helvetica Neue", "Kohinoor Devanagari", "Thonburi"]);
        // Fonts of scripts the text lacks would be loaded for nothing.
        let hindi = font_line("लॉन्च योजना");
        assert!(!hindi.contains("Hiragino") && !hindi.contains("Thonburi"), "{hindi}");
        let plain = font_line("Plain text → arrows");
        assert!(!plain.contains("Hiragino") && !plain.contains("Kohinoor"), "{plain}");

        let svg = |source: &str| String::from_utf8(assets::mermaid(source, false).unwrap().bytes).unwrap();
        assert!(svg("flowchart TD\n  A[问题] --> B[实验]").contains("font-family:'Hiragino Sans GB',"));
        assert!(svg("flowchart TD\n  A[การทดลอง] --> B[ผลลัพธ์]").contains("font-family:'Thonburi',"));
        let latin = svg("flowchart TD\n  A[Question] --> B[Result]");
        assert!(!latin.contains("Thonburi") && !latin.contains("Hiragino"), "Latin labels keep the diagram's fonts");
    }

    #[test]
    fn task_checkboxes_are_drawn_not_typed() {
        let doc = "- [x] done\n- [ ] open\n\n* plain\n* [x] mixed\n\n1. [ ] numbered\n";
        let (typst, _) = pdf::to_typst(doc, &options());
        // No font on iOS has ☐ or ☑: they printed as a missing-glyph box.
        assert!(!typst.contains('☐') && !typst.contains('☑'), "{typst}");
        assert_eq!(typst.matches("#context box(").count(), 4, "{typst}");
        assert_eq!(typst.matches("curve.line(").count(), 4, "a tick in each of the two checked boxes");
        assert!(typst.contains("marker: [], body-indent: 0pt"), "a pure task list has the boxes as its markers");
        assert!(to_pdf(doc, &options()).unwrap().starts_with(b"%PDF"));
    }

    #[test]
    fn pdf_compiles_with_typst_special_characters() {
        let (source, files) = pdf::to_typst(DOC, &options());
        assert!(source.contains("#outline("), "[TOC] becomes an outline");
        assert!(source.contains("#highlight("), "==mark== highlighted");
        assert!(source.contains("#footnote["));
        assert!(files.len() >= 3, "mermaid, display math, inline math");
        let pdf = to_pdf(DOC, &options()).expect("pdf");
        assert!(pdf.starts_with(b"%PDF"));
    }
}
