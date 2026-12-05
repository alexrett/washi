//! A standalone HTML file: one page, styles inside, pictures embedded as
//! `data:` URLs, so it can be mailed or opened anywhere.

use base64::Engine as _;

use crate::assets::{self, Downloads, Picture};
use crate::{Options, highlight_spans, image_urls};

const STYLE: &str = r#"
:root { color-scheme: light; }
body { max-width: 46rem; margin: 3rem auto; padding: 0 1.5rem; font: 16px/1.6 FONT; color: #1f2328; background: #fff; }
h1, h2, h3, h4, h5, h6 { line-height: 1.25; margin: 1.6em 0 .6em; }
h1 { font-size: 2em; } h2 { font-size: 1.5em; } h3 { font-size: 1.25em; }
p, ul, ol, blockquote, pre, table, figure { margin: 0 0 1em; }
a { color: #0969da; }
code, pre { font-family: MONO; font-size: .9em; }
code { background: #f3f4f6; padding: .1em .3em; border-radius: 4px; }
pre { background: #f6f8fa; padding: .9em 1em; border-radius: 6px; overflow-x: auto; }
pre code { background: none; padding: 0; }
blockquote { margin-left: 0; padding: 0 1em; color: #59636e; border-left: .25em solid #d1d9e0; }
table { border-collapse: collapse; }
th, td { border: 1px solid #d1d9e0; padding: .4em .8em; overflow-wrap: anywhere; }
th { background: #f6f8fa; }
img { max-width: 100%; }
hr { border: 0; border-top: 1px solid #d1d9e0; margin: 2em 0; }
figure.diagram, div.math { text-align: center; }
img.math-inline { vertical-align: var(--depth); }
li:has(> input[type="checkbox"]) { list-style: none; margin-left: -1.3em; }
.footnotes { font-size: .9em; color: #59636e; }
mark { background: #fff3a3; color: inherit; padding: 0 .1em; }
nav.toc { margin: 0 0 1.5em; }
nav.toc a { display: block; text-decoration: none; line-height: 1.8; }
.markdown-alert { padding: .5em 1em; margin: 0 0 1em; border-left: .25em solid var(--c); background: color-mix(in srgb, var(--c) 7%, transparent); border-radius: 0 6px 6px 0; }
.markdown-alert > :last-child { margin-bottom: 0; }
.markdown-alert-title { font-weight: 600; color: var(--c); margin: 0 0 .4em; }
.markdown-alert-note { --c: #0969da; } .markdown-alert-tip { --c: #1a7f37; } .markdown-alert-important { --c: #8250df; }
.markdown-alert-warning { --c: #9a6700; } .markdown-alert-caution { --c: #cf222e; }
kbd { font-family: MONO; font-size: .85em; padding: .1em .4em; border: 1px solid #d1d9e0; border-bottom-width: 2px; border-radius: 4px; background: #f6f8fa; }
details summary { cursor: pointer; font-weight: 600; }
"#;

pub fn to_html(markdown: &str, options: &Options) -> String {
    let mut compile = markdown::CompileOptions::gfm();
    // The user's own document: keep its HTML (details, mark, br…).
    compile.allow_dangerous_html = true;
    compile.allow_dangerous_protocol = true;
    let md_options = markdown::Options {
        parse: note_core::blocks::parse_options(),
        compile,
    };
    let body = markdown::to_html_with_options(markdown, &md_options).unwrap_or_else(|_| markdown::to_html(markdown));
    let body = replace_blocks(&body, "<pre><code class=\"language-mermaid\">", "</code></pre>", |src| {
        let svg = assets::mermaid(src, false)?;
        Some(format!("<figure class=\"diagram\">{}</figure>", img_tag(&svg, None, "diagram")))
    });
    let body = replace_blocks(&body, "<pre><code class=\"language-math math-display\">", "</code></pre>", |src| {
        let svg = assets::math(src, true, assets::BLACK)?;
        Some(format!("<div class=\"math\">{}</div>", img_tag(&svg, Some(1.21), "math-display")))
    });
    let body = replace_blocks(&body, "<code class=\"language-math math-inline\">", "</code>", |src| {
        let svg = assets::math(src, false, assets::BLACK)?;
        Some(img_tag(&svg, Some(1.0), "math-inline"))
    });
    let downloads = Downloads::fetch(image_urls(&crate::parse(markdown)));
    let body = embed_images(&body, options, &downloads);
    let body = highlight(&body);
    let body = alerts(&body);
    let (body, headings) = heading_ids(&body);
    let body = toc(&body, &headings);

    let font = options
        .font_family
        .as_deref()
        .map(|f| format!("\"{}\", ", f.replace('"', "")))
        .unwrap_or_default()
        + "-apple-system, BlinkMacSystemFont, \"Segoe UI\", \"Helvetica Neue\", Arial, \"Noto Sans\", sans-serif";
    let mono = options
        .mono_font_family
        .as_deref()
        .map(|f| format!("\"{}\", ", f.replace('"', "")))
        .unwrap_or_default()
        + "ui-monospace, Menlo, Consolas, \"DejaVu Sans Mono\", monospace";
    let style = STYLE.replace("MONO", &mono).replace("FONT", &font);
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{style}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n",
        escape(&options.title)
    )
}

/// `<img>` for a picture; `em` sizes math in em, else CSS pixels.
fn img_tag(picture: &Picture, em: Option<f32>, class: &str) -> String {
    let data = base64::engine::general_purpose::STANDARD.encode(&picture.bytes);
    let (w, h, extra) = match em {
        Some(scale) => (
            format!("{:.3}em", picture.width * scale),
            format!("{:.3}em", picture.height * scale),
            format!(" style=\"--depth: -{:.3}em\"", picture.depth * scale),
        ),
        None => (format!("{:.0}px", picture.width), format!("{:.0}px", picture.height), String::new()),
    };
    format!(
        "<img class=\"{class}\" src=\"data:{};base64,{data}\" style=\"width:{w};height:{h};max-width:100%\"{extra} alt=\"\">",
        picture.kind.mime()
    )
}

/// Replace every `open … close` span whose (HTML-escaped) content renders,
/// leaving the rest as it was.
fn replace_blocks(html: &str, open: &str, close: &str, render: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find(open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(close) else { break };
        out.push_str(&rest[..start]);
        let source = unescape(&after[..end]);
        match render(source.trim_end_matches('\n')) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(&rest[start..start + open.len() + end + close.len()]),
        }
        rest = &after[end + close.len()..];
    }
    out.push_str(rest);
    out
}

/// Local images become `data:` URLs so the file stands alone.
fn embed_images(html: &str, options: &Options, downloads: &Downloads) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<img src=\"") {
        let value_start = start + "<img src=\"".len();
        let Some(len) = rest[value_start..].find('"') else { break };
        out.push_str(&rest[..value_start]);
        let url = unescape(&rest[value_start..value_start + len]);
        match assets::load_image(&url, options.base_dir.as_deref(), downloads) {
            Some(picture) => {
                let data = base64::engine::general_purpose::STANDARD.encode(&picture.bytes);
                out.push_str(&format!("data:{};base64,{data}", picture.kind.mime()));
            }
            None => out.push_str(&rest[value_start..value_start + len]),
        }
        rest = &rest[value_start + len..];
    }
    out.push_str(rest);
    out
}

/// Typora's `==highlight==` in text (not in tags, code or preformatted
/// blocks) becomes `<mark>`.
fn highlight(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    // Depth inside <code>/<pre>.
    let mut code = 0usize;
    while !rest.is_empty() {
        let text_end = rest.find('<').unwrap_or(rest.len());
        let text = &rest[..text_end];
        if code == 0 && text.contains("==") {
            for (piece, marked) in highlight_spans(text) {
                if marked {
                    out.push_str("<mark>");
                    out.push_str(piece);
                    out.push_str("</mark>");
                } else {
                    out.push_str(piece);
                }
            }
        } else {
            out.push_str(text);
        }
        rest = &rest[text_end..];
        if rest.is_empty() {
            break;
        }
        let tag_end = rest.find('>').map(|i| i + 1).unwrap_or(rest.len());
        let tag = &rest[..tag_end];
        let name: String = tag
            .trim_start_matches('<')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '/')
            .collect::<String>()
            .to_ascii_lowercase();
        match name.as_str() {
            "code" | "pre" => code += 1,
            "/code" | "/pre" => code = code.saturating_sub(1),
            _ => {}
        }
        out.push_str(tag);
        rest = &rest[tag_end..];
    }
    out
}

/// Give every `<hN>` an id (a slug of its text, unique) so the table of
/// contents can link to it; returns the headings as `(level, id, html)`.
/// GitHub alerts as GitHub draws them: `<blockquote><p>[!NOTE] …` becomes
/// a titled `markdown-alert` box.
fn alerts(html: &str) -> String {
    const OPEN: &str = "<blockquote>\n<p>";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(OPEN) {
        out.push_str(&rest[..at]);
        let after = &rest[at + OPEN.len()..];
        let Some((kind, len)) = note_core::alert::marker(after) else {
            out.push_str(OPEN);
            rest = after;
            continue;
        };
        // The matching </blockquote>, past any nested quotes.
        let mut depth = 1;
        let mut i = 0;
        let close = loop {
            let next_open = after[i..].find("<blockquote>");
            let Some(next_close) = after[i..].find("</blockquote>") else { break None };
            match next_open {
                Some(o) if o < next_close => {
                    depth += 1;
                    i += o + 1;
                }
                _ => {
                    depth -= 1;
                    if depth == 0 {
                        break Some(i + next_close);
                    }
                    i += next_close + 1;
                }
            }
        };
        let Some(close) = close else {
            out.push_str(OPEN);
            rest = after;
            continue;
        };
        let body = after[len..close].trim_start();
        let body = body.strip_prefix("</p>").map(str::trim_start).map(str::to_string).unwrap_or_else(|| format!("<p>{body}"));
        out.push_str(&format!(
            "<div class=\"markdown-alert markdown-alert-{kind}\">\n<p class=\"markdown-alert-title\">{}</p>\n{}</div>",
            crate::alert_title(kind),
            body
        ));
        rest = &after[close + "</blockquote>".len()..];
    }
    out.push_str(rest);
    out
}

fn heading_ids(html: &str) -> (String, Vec<(u8, String, String)>) {
    let mut out = String::with_capacity(html.len());
    let mut headings = Vec::new();
    let mut used = std::collections::HashSet::new();
    let mut rest = html;
    while let Some(start) = find_heading(rest) {
        let level = rest.as_bytes()[start + 2] - b'0';
        let open_len = 4;
        let close = format!("</h{level}>");
        let Some(len) = rest[start + open_len..].find(&close) else { break };
        let inner = &rest[start + open_len..start + open_len + len];
        let text = unescape(&strip_tags(inner));
        let base = note_core::links::slug(&text);
        let mut id = base.clone();
        let mut n = 1;
        while !used.insert(id.clone()) {
            id = format!("{base}-{n}");
            n += 1;
        }
        out.push_str(&rest[..start]);
        out.push_str(&format!("<h{level} id=\"{}\">", escape(&id)));
        out.push_str(inner);
        out.push_str(&close);
        headings.push((level, id, inner.to_string()));
        rest = &rest[start + open_len + len + close.len()..];
    }
    out.push_str(rest);
    (out, headings)
}

/// The next bare `<h1>`…`<h6>` tag (as the Markdown compiler writes them).
fn find_heading(html: &str) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut from = 0;
    while let Some(i) = html[from..].find("<h").map(|i| i + from) {
        if bytes.get(i + 2).is_some_and(|b| (b'1'..=b'6').contains(b)) && bytes.get(i + 3) == Some(&b'>') {
            return Some(i);
        }
        from = i + 2;
    }
    None
}


/// Typora's `[TOC]` paragraph becomes a list of links to the headings.
fn toc(html: &str, headings: &[(u8, String, String)]) -> String {
    let top = headings.iter().map(|h| h.0).min().unwrap_or(1);
    let mut nav = String::from("<nav class=\"toc\">\n");
    for (level, id, inner) in headings {
        // Links inside a link are not allowed: keep their text.
        let label = strip_links(inner);
        nav.push_str(&format!(
            "<a href=\"#{}\" style=\"padding-left: {}em\">{label}</a>\n",
            escape(id),
            1.2 * (level - top) as f32
        ));
    }
    nav.push_str("</nav>");
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<p>") {
        let after = &rest[start + 3..];
        let Some(end) = after.find("</p>") else { break };
        out.push_str(&rest[..start]);
        if after[..end].trim().eq_ignore_ascii_case("[toc]") {
            out.push_str(&nav);
        } else {
            out.push_str(&rest[start..start + 3 + end + 4]);
        }
        rest = &after[end + 4..];
    }
    out.push_str(rest);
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

/// `html` without its `<a …>` / `</a>` tags (their text stays).
fn strip_links(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let end = rest[start..].find('>').map(|i| start + i + 1).unwrap_or(rest.len());
        let tag = rest[start..end].to_ascii_lowercase();
        if !(tag.starts_with("<a ") || tag == "<a>" || tag == "</a>") {
            out.push_str(&rest[start..end]);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
