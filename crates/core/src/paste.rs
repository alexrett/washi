//! Rich paste: clipboard HTML (from Word, Google Docs, browsers, mail) to
//! Markdown, and Markdown to HTML for rich copy.
//!
//! Converters read HTML elements, but office suites encode formatting their
//! own way, so the HTML is cleaned first on a DOM:
//! - Word lists are paragraphs with `mso-list:lN levelM` and a fake marker
//!   (`·`, `o`, `1.`) in a `mso-list:Ignore` span; they become real nested
//!   `<ul>`/`<ol>`.
//! - Google Docs and Word put bold, italic and strikethrough in `style`
//!   attributes of spans; they become `<strong>`, `<em>`, `<del>`.
//! - Google Docs wraps everything in `<b style="font-weight:normal">`, which
//!   is not bold; it is unwrapped.
//! - Apple's HTML (TextEdit, Pages, Notes, RTF converted by AppKit) puts
//!   styles in `<style>` classes, headings as paragraphs in a bigger font,
//!   and nested lists directly inside lists: class styles are inlined, big
//!   short paragraphs become headings, nested lists move into their item.
//! - Comments, `<style>`, `<meta>`, `<o:p>` and similar noise are dropped.

use std::cell::RefCell;
use std::rc::Rc;

use html5ever::tendril::TendrilSink;
use html5ever::{Attribute, LocalName, QualName, ns, namespace_url, parse_document, serialize};
use markup5ever_rcdom::{Handle, Node, NodeData, RcDom, SerializableHandle};

/// Clipboard HTML as Markdown in the editor's style.
/// Cells copied from a spreadsheet (Excel, Numbers, Google Sheets: rows of
/// tab-separated text) as a Markdown table, the first row its header. `None`
/// unless every line has a tab and there are at least two lines.
pub fn tsv_to_table(text: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n");
    let rows: Vec<Vec<String>> = text
        .trim_end_matches('\n')
        .split('\n')
        .map(|line| line.split('\t').map(|c| c.trim().replace('|', "\\|")).collect())
        .collect();
    if rows.len() < 2 || rows.iter().any(|r| r.len() < 2) {
        return None;
    }
    // Lines indented with tabs are code, not cells.
    if text.lines().any(|l| l.starts_with('\t')) {
        return None;
    }
    // A quoted cell with a line break inside reads as broken rows: leave it.
    if text.matches('"').count() % 2 == 1 {
        return None;
    }
    // Rows copied from a browser or a sheet often end in a tab: no column.
    let columns = (1..=rows.iter().map(Vec::len).max()?)
        .rev()
        .find(|&n| rows.iter().any(|r| r.get(n - 1).is_some_and(|c| !c.is_empty())))?;
    if columns < 2 {
        return None;
    }
    let line = |row: &[String]| {
        let cells: Vec<String> = (0..columns).map(|i| row.get(i).cloned().unwrap_or_default()).collect();
        format!("| {} |", cells.join(" | "))
    };
    let mut out = vec![line(&rows[0]), format!("|{}", " --- |".repeat(columns))];
    out.extend(rows[1..].iter().map(|r| line(r)));
    Some(out.join("\n"))
}

pub fn html_to_markdown(html: &str) -> String {
    let cleaned = clean_html(html);
    let markdown = match html_to_markdown_rs::convert(&cleaned, None) {
        Ok(result) => result.content.unwrap_or_default(),
        Err(_) => String::new(),
    };
    tidy(&markdown)
}

/// Markdown as an HTML fragment for the clipboard (GFM, so tables, task
/// lists and strikethrough survive into Word, Google Docs or mail).
pub fn markdown_to_html(markdown: &str) -> String {
    let mut options = markdown::Options::gfm();
    options.parse = crate::blocks::parse_options();
    let body = markdown::to_html_with_options(markdown, &options)
        .unwrap_or_else(|_| markdown::to_html(markdown));
    format!("<meta charset=\"utf-8\">{body}")
}

fn tidy(markdown: &str) -> String {
    let text = markdown.replace('\u{a0}', " ");
    // `# **Title**`: a heading is bold already.
    let text: String = text
        .lines()
        .map(|line| {
            let hashes = line.chars().take_while(|c| *c == '#').count();
            let rest = &line[hashes..];
            match rest.strip_prefix(' ').and_then(|r| r.strip_prefix("**")).and_then(|r| r.strip_suffix("**")) {
                Some(inner) if hashes > 0 && !inner.contains("**") => format!("{} {inner}\n", &line[..hashes]),
                _ => format!("{line}\n"),
            }
        })
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut blank_run = 0;
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            blank_run += 1;
            if blank_run > 1 {
                continue;
            }
        } else {
            blank_run = 0;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim().to_string()
}

/// The cleanup described in the module docs, as HTML.
pub fn clean_html(html: &str) -> String {
    let dom = parse_document(RcDom::default(), Default::default()).one(html);
    let root = dom.document.clone();
    inline_class_styles(&root);
    convert_word_lists(&root);
    fix_nested_lists(&root);
    headings_from_font_size(&root);
    clean_node(&root);
    let mut bytes = Vec::new();
    let handle: SerializableHandle = root.into();
    if serialize(&mut bytes, &handle, Default::default()).is_err() {
        return html.to_string();
    }
    String::from_utf8(bytes).unwrap_or_else(|_| html.to_string())
}

// ---- DOM helpers -------------------------------------------------------------

fn tag(node: &Handle) -> Option<String> {
    match &node.data {
        NodeData::Element { name, .. } => Some(name.local.to_string().to_ascii_lowercase()),
        _ => None,
    }
}

fn attr(node: &Handle, key: &str) -> Option<String> {
    match &node.data {
        NodeData::Element { attrs, .. } => attrs
            .borrow()
            .iter()
            .find(|a| a.name.local.as_ref().eq_ignore_ascii_case(key))
            .map(|a| a.value.to_string()),
        _ => None,
    }
}

fn style(node: &Handle) -> String {
    attr(node, "style")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace([' ', '\n', '\r', '\t'], "")
}

fn new_element(name: &str) -> Handle {
    Node::new(NodeData::Element {
        name: QualName::new(None, ns!(html), LocalName::from(name)),
        attrs: RefCell::new(Vec::<Attribute>::new()),
        template_contents: RefCell::new(None),
        mathml_annotation_xml_integration_point: false,
    })
}

fn children(node: &Handle) -> Vec<Handle> {
    node.children.borrow().clone()
}

fn set_parent(child: &Handle, parent: &Handle) {
    child.parent.set(Some(Rc::downgrade(parent)));
}

fn append(parent: &Handle, child: Handle) {
    set_parent(&child, parent);
    parent.children.borrow_mut().push(child);
}

/// Move all children of `from` to the end of `to`.
fn move_children(from: &Handle, to: &Handle) {
    let kids: Vec<Handle> = from.children.borrow_mut().drain(..).collect();
    for kid in kids {
        append(to, kid);
    }
}

fn text_content(node: &Handle) -> String {
    match &node.data {
        NodeData::Text { contents } => contents.borrow().to_string(),
        _ => children(node).iter().map(text_content).collect(),
    }
}

fn is_blank_text(node: &Handle) -> bool {
    match &node.data {
        NodeData::Text { contents } => contents.borrow().trim().is_empty(),
        NodeData::Comment { .. } => true,
        _ => false,
    }
}

fn set_attr(node: &Handle, key: &str, value: &str) {
    if let NodeData::Element { attrs, .. } = &node.data {
        let mut attrs = attrs.borrow_mut();
        match attrs.iter_mut().find(|a| a.name.local.as_ref().eq_ignore_ascii_case(key)) {
            Some(a) => a.value = value.into(),
            None => attrs.push(Attribute {
                name: QualName::new(None, ns!(), LocalName::from(key)),
                value: value.into(),
            }),
        }
    }
}

fn elements(node: &Handle, out: &mut Vec<Handle>) {
    for child in children(node) {
        if matches!(child.data, NodeData::Element { .. }) {
            out.push(child.clone());
            elements(&child, out);
        }
    }
}

// ---- class styles (Apple) ----------------------------------------------------

/// `p.p1 {font: 24px Times}` rules from `<style>`, copied into the `style`
/// attribute of matching elements so the later passes can read them.
fn inline_class_styles(root: &Handle) {
    let mut all = Vec::new();
    elements(root, &mut all);
    let mut rules: Vec<(Option<String>, String, String)> = Vec::new();
    for el in all.iter().filter(|e| tag(e).as_deref() == Some("style")) {
        let css = text_content(el);
        for rule in css.split('}') {
            let Some((selector, body)) = rule.split_once('{') else { continue };
            for sel in selector.split(',') {
                let sel = sel.trim();
                // Only simple `tag.class` / `.class` selectors.
                if sel.contains(' ') || sel.contains(':') {
                    continue;
                }
                if let Some((t, class)) = sel.split_once('.') {
                    let t = (!t.is_empty()).then(|| t.to_ascii_lowercase());
                    rules.push((t, class.to_string(), body.trim().to_string()));
                }
            }
        }
    }
    if rules.is_empty() {
        return;
    }
    for el in &all {
        let Some(classes) = attr(el, "class") else { continue };
        let name = tag(el).unwrap_or_default();
        let mut styles = Vec::new();
        for class in classes.split_whitespace() {
            for (t, c, body) in &rules {
                if c == class && t.as_deref().is_none_or(|t| t == name) {
                    styles.push(body.clone());
                }
            }
        }
        if !styles.is_empty() {
            let own = attr(el, "style").unwrap_or_default();
            styles.push(own);
            set_attr(el, "style", &styles.join(";"));
        }
    }
}

/// `<ul><li>a</li><ul>…</ul></ul>` → the inner list inside the item before it.
fn fix_nested_lists(node: &Handle) {
    let is_list = |n: &Handle| matches!(tag(n).as_deref(), Some("ul") | Some("ol"));
    if is_list(node) {
        let mut out: Vec<Handle> = Vec::new();
        for child in node.children.borrow_mut().drain(..).collect::<Vec<_>>() {
            let prev_li = out.iter().rev().find(|c| !is_blank_text(c)).cloned();
            match prev_li {
                Some(li) if is_list(&child) && tag(&li).as_deref() == Some("li") => append(&li, child),
                _ => out.push(child),
            }
        }
        *node.children.borrow_mut() = out;
    }
    for child in children(node) {
        fix_nested_lists(&child);
    }
}

/// Font size in px from a style (`font: 24.0px Times`, `font-size: 18pt`).
fn font_size(style: &str) -> Option<f32> {
    let at = style.find("font-size:").map(|i| i + 10).or_else(|| style.find("font:").map(|i| i + 5))?;
    let rest = &style[at..];
    let rest = rest.trim_start_matches(|c: char| !c.is_ascii_digit() && c != '.' && c != ';');
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let value: f32 = num.parse().ok()?;
    let unit = &rest[num.len()..];
    if unit.starts_with("px") {
        Some(value)
    } else if unit.starts_with("pt") {
        Some(value * 4. / 3.)
    } else {
        None
    }
}

/// Short paragraphs in a clearly bigger font than the body become headings.
fn headings_from_font_size(root: &Handle) {
    let mut all = Vec::new();
    elements(root, &mut all);
    let paragraphs: Vec<(Handle, f32)> = all
        .into_iter()
        .filter(|e| tag(e).as_deref() == Some("p"))
        .filter_map(|p| {
            // The paragraph's size, or its first styled span's.
            let size = font_size(&style(&p)).or_else(|| {
                let mut inner = Vec::new();
                elements(&p, &mut inner);
                inner.iter().find_map(|e| font_size(&style(e)))
            })?;
            Some((p, size))
        })
        .collect();
    if paragraphs.len() < 2 {
        return;
    }
    // The body size: the most common one.
    let mut counts: Vec<(i32, usize)> = Vec::new();
    for (_, size) in &paragraphs {
        let key = size.round() as i32;
        match counts.iter_mut().find(|(k, _)| *k == key) {
            Some((_, n)) => *n += 1,
            None => counts.push((key, 1)),
        }
    }
    let body = counts.iter().max_by_key(|(_, n)| *n).map(|(k, _)| *k as f32).unwrap_or(16.);
    for (p, size) in paragraphs {
        let ratio = size / body;
        let level = if ratio >= 1.9 {
            "h1"
        } else if ratio >= 1.45 {
            "h2"
        } else if ratio >= 1.2 {
            "h3"
        } else {
            continue;
        };
        let text = text_content(&p);
        if text.trim().is_empty() || text.chars().count() > 200 {
            continue;
        }
        // The <p> keeps a marker and its children move into a heading;
        // `clean_node` then puts the heading in the paragraph's place.
        let heading = new_element(level);
        move_children(&p, &heading);
        append(&p, heading);
        set_attr(&p, "data-heading", level);
    }
}

// ---- Word lists --------------------------------------------------------------

/// `mso-list:l0 level2 lfo1` → level 2.
fn word_list_level(node: &Handle) -> Option<usize> {
    if tag(node).as_deref() != Some("p") {
        return None;
    }
    let style = style(node);
    let at = style.find("mso-list:")?;
    let rest = &style[at..];
    if rest.starts_with("mso-list:ignore") || rest.starts_with("mso-list:none") {
        return None;
    }
    let level_at = rest.find("level")? + 5;
    let digits: String = rest[level_at..].chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|l| *l >= 1)
}

/// The fake marker span and whether it reads like a number (`1.`, `a)`, `iv.`).
fn take_marker(node: &Handle) -> bool {
    let mut marker = None;
    find_ignore_span(node, &mut marker);
    let Some((parent, span)) = marker else { return false };
    let text = text_content(&span).replace('\u{a0}', " ");
    parent.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, &span));
    let text = text.trim();
    let head: String = text.chars().take_while(|c| *c != '.' && *c != ')').collect();
    !head.is_empty()
        && (head.chars().all(|c| c.is_ascii_digit())
            || (head.chars().count() <= 4 && head.chars().all(|c| c.is_ascii_alphabetic())))
        && text.len() > head.len()
}

fn find_ignore_span(node: &Handle, found: &mut Option<(Handle, Handle)>) {
    for child in children(node) {
        if found.is_some() {
            return;
        }
        if tag(&child).as_deref() == Some("span") && style(&child).contains("mso-list:ignore") {
            *found = Some((node.clone(), child.clone()));
            return;
        }
        find_ignore_span(&child, found);
    }
}

fn convert_word_lists(node: &Handle) {
    let kids = children(node);
    if kids.iter().any(|k| word_list_level(k).is_some()) {
        let mut out: Vec<Handle> = Vec::with_capacity(kids.len());
        // Open lists: (level, list element).
        let mut stack: Vec<(usize, Handle)> = Vec::new();
        let mut pending_blank: Vec<Handle> = Vec::new();
        for kid in kids {
            if let Some(level) = word_list_level(&kid) {
                pending_blank.clear();
                let ordered = take_marker(&kid);
                let li = new_element("li");
                move_children(&kid, &li);
                while stack.last().is_some_and(|(l, _)| *l > level) {
                    stack.pop();
                }
                let need_new = match stack.last() {
                    None => true,
                    Some((l, list)) => {
                        *l < level || (tag(list).as_deref() == Some("ol")) != ordered
                    }
                };
                if need_new {
                    if stack.last().is_some_and(|(l, _)| *l == level) {
                        stack.pop();
                    }
                    let list = new_element(if ordered { "ol" } else { "ul" });
                    match stack.last() {
                        Some((_, parent)) => {
                            let last_li = children(parent).into_iter().rev().find(|c| tag(c).as_deref() == Some("li"));
                            match last_li {
                                Some(li) => append(&li, list.clone()),
                                None => append(parent, list.clone()),
                            }
                        }
                        None => {
                            set_parent(&list, node);
                            out.push(list.clone());
                        }
                    }
                    stack.push((level, list));
                }
                let (_, list) = stack.last().expect("a list is open");
                append(list, li);
            } else if !stack.is_empty() && is_blank_text(&kid) {
                // Whitespace between list paragraphs does not end the list.
                pending_blank.push(kid);
            } else {
                stack.clear();
                out.append(&mut pending_blank);
                out.push(kid);
            }
        }
        out.append(&mut pending_blank);
        *node.children.borrow_mut() = out;
    }
    for child in children(node) {
        convert_word_lists(&child);
    }
}

// ---- styles and noise --------------------------------------------------------

const DROP: &[&str] = &["style", "script", "meta", "title", "xml", "link", "o:p", "head"];

fn bold(style: &str) -> Option<bool> {
    let at = style.find("font-weight:")? + "font-weight:".len();
    let value: String = style[at..].chars().take_while(|c| *c != ';').collect();
    Some(match value.as_str() {
        "bold" | "bolder" => true,
        "normal" | "lighter" => false,
        v => v.parse::<u32>().map(|w| w >= 600).unwrap_or(false),
    })
}

fn clean_node(node: &Handle) {
    let mut out: Vec<Handle> = Vec::new();
    for child in children(node) {
        match &child.data {
            NodeData::Comment { .. } | NodeData::ProcessingInstruction { .. } => continue,
            NodeData::Element { .. } => {}
            _ => {
                out.push(child);
                continue;
            }
        }
        let name = tag(&child).unwrap_or_default();
        if DROP.contains(&name.as_str()) {
            continue;
        }
        clean_node(&child);
        let style = style(&child);
        // `<b style="font-weight:normal">` (Google Docs' wrapper) is not bold.
        if matches!(name.as_str(), "b" | "strong") && bold(&style) == Some(false) {
            // Take the children out: rcdom's Drop empties the subtree of a
            // dropped node, even nodes still referenced elsewhere.
            let kids: Vec<Handle> = child.children.borrow_mut().drain(..).collect();
            for kid in kids {
                set_parent(&kid, node);
                out.push(kid);
            }
            continue;
        }
        if name == "span" || name == "font" {
            let mut wrappers = Vec::new();
            if bold(&style) == Some(true) {
                wrappers.push("strong");
            }
            if style.contains("font-style:italic") {
                wrappers.push("em");
            }
            if style.contains("line-through") {
                wrappers.push("del");
            }
            if !wrappers.is_empty() {
                let outer = new_element(wrappers[0]);
                let mut inner = outer.clone();
                for name in &wrappers[1..] {
                    let el = new_element(name);
                    append(&inner, el.clone());
                    inner = el;
                }
                move_children(&child, &inner);
                set_parent(&outer, node);
                out.push(outer);
                continue;
            }
        }
        // A paragraph that became a heading: the heading replaces it.
        if name == "p" && attr(&child, "data-heading").is_some() {
            let kids: Vec<Handle> = child.children.borrow_mut().drain(..).collect();
            for kid in kids {
                set_parent(&kid, node);
                out.push(kid);
            }
            continue;
        }
        // `<li><p>…</p></li>` (Google Docs) would make every list loose.
        if name == "li" {
            let elements: Vec<Handle> = children(&child).into_iter().filter(|c| !is_blank_text(c)).collect();
            if let [only] = elements.as_slice()
                && tag(only).as_deref() == Some("p")
            {
                let p = only.clone();
                child.children.borrow_mut().clear();
                move_children(&p, &child);
            }
        }
        out.push(child);
    }
    *node.children.borrow_mut() = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        std::fs::read_to_string(format!("{}/tests/fixtures/paste/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn word_lists_marks_and_tables() {
        let md = html_to_markdown(&fixture("word.html"));
        println!("{md}");
        assert!(md.starts_with("# Заголовок из Word"), "{md}");
        assert!(md.contains("**жирным**") && md.contains("*курсивом*"), "{md}");
        assert!(md.contains("~~зачёркнутым~~"), "{md}");
        assert!(md.contains("[ссылка](https://example.com)"), "{md}");
        assert!(
            md.contains("- Первый пункт\n  - Вложенный пункт\n- Второй пункт")
                || md.contains("- Первый пункт\n  * Вложенный пункт\n- Второй пункт"),
            "{md}"
        );
        assert!(md.contains("1. Раз\n2. Два"), "{md}");
        assert!(md.contains("| яблоко"), "{md}");
        assert!(!md.contains("MsoNormal") && !md.contains('·') && !md.contains("<!--"), "{md}");
    }

    #[test]
    fn google_docs_styles() {
        let md = html_to_markdown(&fixture("gdocs.html"));
        println!("{md}");
        assert!(md.starts_with("## Раздел из Google Docs"), "{md}");
        assert!(md.contains("Текст и **жирный** и *курсив* и [ссылка](https://example.com)"), "{md}");
        assert!(md.contains("- пункт один\n- пункт два"), "{md}");
        assert!(!md.starts_with("**") && !md.ends_with("**"), "{md}");
    }

    #[test]
    fn browser_html() {
        let md = html_to_markdown(&fixture("web.html"));
        println!("{md}");
        assert!(md.contains("```rust\nfn main() {"), "{md}");
        assert!(md.contains("> Цитата"), "{md}");
        assert!(md.contains("![картинка](https://example.com/a.png)"), "{md}");
        assert!(md.contains("| A | B |"), "{md}");
    }

    #[test]
    fn apple_rtf_html() {
        let md = html_to_markdown(&fixture("cocoa.html"));
        println!("{md}");
        assert!(md.starts_with("# Заголовок из Word\n"), "{md}");
        assert!(md.contains("~~зачёркнутым~~"), "{md}");
        assert!(md.contains("**жирным**") && md.contains("*курсивом*"), "{md}");
        assert!(
            md.contains("- Первый пункт\n  - Вложенный пункт\n- Второй пункт")
                || md.contains("- Первый пункт\n  * Вложенный пункт\n- Второй пункт"),
            "{md}"
        );
        assert!(md.contains("| яблоко"), "{md}");
        assert!(!md.contains("font-kerning"), "{md}");
    }

    #[test]
    fn markdown_to_html_for_copy() {
        let html = markdown_to_html("# T\n\n**b** ~~s~~\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n- [x] done\n");
        assert!(html.contains("<h1>T</h1>"), "{html}");
        assert!(html.contains("<strong>b</strong>"), "{html}");
        assert!(html.contains("<del>s</del>"), "{html}");
        assert!(html.contains("<table>"), "{html}");
        assert!(html.contains("checkbox"), "{html}");
    }

    #[test]
    fn spreadsheet_cells_become_a_table() {
        let tsv = "Name\tPrice\r\nTea\t3\r\nCake | big\t\r\n";
        assert_eq!(
            super::tsv_to_table(tsv).unwrap(),
            "| Name | Price |\n| --- | --- |\n| Tea | 3 |\n| Cake \\| big |  |"
        );
        assert!(super::tsv_to_table("one line\twith tab").is_none());
        assert_eq!(
            super::tsv_to_table("a\tb\t\nc\td\t\n").unwrap(),
            "| a | b |\n| --- | --- |\n| c | d |",
            "a trailing tab makes no column"
        );
        assert!(super::tsv_to_table("plain\ntext").is_none());
        assert!(super::tsv_to_table("if x {\n\tgo()\n\tstop()\n}").is_none());
    }
}
