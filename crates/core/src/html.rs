//! A small, forgiving HTML parser for the HTML people put in Markdown:
//! `<img>`, `<p align="center">`, tables, `<details>`, `<kbd>`, comments.
//! Not a browser: no scripts, no CSS beyond `text-align`, and broken markup
//! is closed as well as it can be rather than rejected.

/// A node of parsed HTML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Element(Element),
    /// Text with entities decoded.
    Text(String),
    /// The inside of `<!-- … -->`.
    Comment(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Element {
    /// Lowercase.
    pub tag: String,
    /// Names lowercase, values with entities decoded.
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// `left`, `center` or `right`, from `align` or `style="text-align: …"`.
    pub fn align(&self) -> Option<&'static str> {
        let from = |value: &str| match value.trim().to_ascii_lowercase().as_str() {
            "center" | "middle" => Some("center"),
            "right" | "end" => Some("right"),
            "left" | "start" => Some("left"),
            _ => None,
        };
        if self.tag == "center" {
            return Some("center");
        }
        if let Some(align) = self.attr("align").and_then(from) {
            return Some(align);
        }
        let style = self.attr("style")?.to_ascii_lowercase();
        style
            .split(';')
            .filter_map(|decl| decl.split_once(':'))
            .find(|(name, _)| name.trim() == "text-align")
            .and_then(|(_, value)| from(value))
    }

    /// All the text inside, entities decoded, spaces collapsed.
    pub fn text(&self) -> String {
        fn walk(nodes: &[Node], out: &mut String) {
            for node in nodes {
                match node {
                    Node::Text(t) => out.push_str(t),
                    Node::Element(e) if e.tag == "br" => out.push(LINE_BREAK),
                    Node::Element(e) => walk(&e.children, out),
                    Node::Comment(_) => {}
                }
            }
        }
        let mut out = String::new();
        walk(&self.children, &mut out);
        collapse_spaces(&out)
            .split(LINE_BREAK)
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n")
            .trim_matches(' ')
            .to_string()
    }
}

/// Elements that never have children.
pub fn is_void(tag: &str) -> bool {
    matches!(
        tag,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta" | "source" | "track" | "wbr"
    )
}

/// Elements laid out as blocks (the rest flow inline).
/// A YouTube video's id from an embed, watch or short link.
pub fn youtube_id(url: &str) -> Option<&str> {
    let rest = url.split("://").nth(1).unwrap_or(url).trim_start_matches("www.").trim_start_matches("m.");
    let id = if let Some(r) = rest.strip_prefix("youtu.be/") {
        r
    } else if let Some(r) = rest
        .strip_prefix("youtube.com/embed/")
        .or_else(|| rest.strip_prefix("youtube-nocookie.com/embed/"))
        .or_else(|| rest.strip_prefix("youtube.com/shorts/"))
    {
        r
    } else if rest.starts_with("youtube.com/watch") {
        rest.split(['?', '&']).find_map(|kv| kv.strip_prefix("v="))?
    } else {
        return None;
    };
    let id = id.split(['?', '&', '/', '#']).next()?;
    (!id.is_empty()).then_some(id)
}

/// Where a `<video>`, `<audio>`, `<iframe>`, `<embed>` or `<object>` points:
/// its `src` (`data`), or its first `<source>`'s.
pub fn media_source(e: &Element) -> Option<String> {
    e.attr("src").or_else(|| e.attr("data")).map(str::to_string).or_else(|| {
        e.children.iter().find_map(|n| match n {
            Node::Element(s) if s.tag == "source" => s.attr("src").map(str::to_string),
            _ => None,
        })
    })
}

/// The page to open for media at `src`: a YouTube embed as its watch page.
pub fn media_link(src: &str) -> String {
    match youtube_id(src) {
        Some(id) => format!("https://www.youtube.com/watch?v={id}"),
        None => src.to_string(),
    }
}

/// Tags GPUI can't play or show, drawn and exported as a link to the media.
pub fn is_media(tag: &str) -> bool {
    matches!(tag, "video" | "audio" | "iframe" | "embed" | "object")
}

pub fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "address" | "article" | "aside" | "blockquote" | "center" | "dd" | "details" | "div" | "dl" | "dt"
            | "figcaption" | "figure" | "footer" | "form" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
            | "header" | "hr" | "li" | "main" | "nav" | "ol" | "p" | "pre" | "section" | "summary"
            | "table" | "tbody" | "td" | "tfoot" | "th" | "thead" | "tr" | "ul" | "caption"
    )
}

/// Parse `html` into nodes. Never fails.
pub fn parse(html: &str) -> Vec<Node> {
    let mut stack: Vec<Element> = vec![Element { tag: "#root".into(), ..Default::default() }];
    let mut rest = html;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            let (comment, next) = match after.find("-->") {
                Some(end) => (&after[..end], &after[end + 3..]),
                None => (after, ""),
            };
            push(&mut stack, Node::Comment(comment.trim().to_string()));
            rest = next;
            continue;
        }
        if rest.starts_with('<')
            && let Some((tag, end)) = read_tag(rest)
        {
            rest = &rest[end..];
            match tag {
                Tag::Open { element, self_closing } => {
                    implicit_close(&mut stack, &element.tag);
                    if self_closing || is_void(&element.tag) {
                        push(&mut stack, Node::Element(element));
                    } else if matches!(element.tag.as_str(), "script" | "style" | "textarea" | "title") {
                        // Raw text up to the closing tag.
                        let close = format!("</{}", element.tag);
                        let end = rest.to_ascii_lowercase().find(&close).unwrap_or(rest.len());
                        let mut element = element;
                        element.children.push(Node::Text(rest[..end].to_string()));
                        rest = &rest[end..];
                        if let Some(gt) = rest.find('>') {
                            rest = &rest[gt + 1..];
                        }
                        push(&mut stack, Node::Element(element));
                    } else {
                        stack.push(element);
                    }
                }
                Tag::Close(name) => {
                    if let Some(pos) = stack.iter().rposition(|e| e.tag == name)
                        && pos > 0
                    {
                        while stack.len() > pos {
                            close_top(&mut stack);
                        }
                    }
                }
                Tag::Other => {}
            }
            continue;
        }
        // Text up to the next tag (a stray `<` is text).
        let next = rest[1..].find('<').map_or(rest.len(), |i| i + 1);
        push(&mut stack, Node::Text(decode_entities(&rest[..next])));
        rest = &rest[next..];
    }
    while stack.len() > 1 {
        close_top(&mut stack);
    }
    stack.pop().map(|root| root.children).unwrap_or_default()
}

/// One tag on its own, as an inline HTML atom holds it (`<img src=…>`,
/// `</kbd>`): the element (no children) and whether it is a closing tag.
pub fn parse_tag(source: &str) -> Option<(Element, bool)> {
    match read_tag(source.trim())?.0 {
        Tag::Open { element, .. } => Some((element, false)),
        Tag::Close(tag) => Some((Element { tag, ..Default::default() }, true)),
        Tag::Other => None,
    }
}

fn push(stack: &mut [Element], node: Node) {
    if let Some(top) = stack.last_mut() {
        top.children.push(node);
    }
}

fn close_top(stack: &mut Vec<Element>) {
    if stack.len() > 1 {
        let element = stack.pop().expect("more than the root");
        push(stack, Node::Element(element));
    }
}

/// Close what an opening `tag` ends without saying so: a new `<p>` or
/// block ends a `<p>`, `<li>` ends an `<li>`, a row or cell ends a cell.
fn implicit_close(stack: &mut Vec<Element>, tag: &str) {
    let closes: &[&str] = match tag {
        "li" => &["li"],
        "dt" | "dd" => &["dt", "dd"],
        "tr" => &["td", "th", "tr"],
        "td" | "th" => &["td", "th"],
        "thead" | "tbody" | "tfoot" => &["td", "th", "tr", "thead", "tbody", "tfoot"],
        t if is_block(t) => &["p"],
        _ => return,
    };
    // Only within the nearest list or table, not across it.
    let boundary = ["ul", "ol", "table", "dl"];
    while let Some(top) = stack.last() {
        if stack.len() > 1 && closes.contains(&top.tag.as_str()) && !boundary.contains(&top.tag.as_str()) {
            close_top(stack);
            if !matches!(tag, "tr" | "thead" | "tbody" | "tfoot") {
                break;
            }
        } else {
            break;
        }
    }
}

enum Tag {
    Open { element: Element, self_closing: bool },
    Close(String),
    /// `<!DOCTYPE …>` and the like.
    Other,
}

/// The tag at the start of `s` and where it ends; `None` if `<` doesn't
/// start a tag.
fn read_tag(s: &str) -> Option<(Tag, usize)> {
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'<') {
        return None;
    }
    if s.starts_with("<!") || s.starts_with("<?") {
        let end = s.find('>')? + 1;
        return Some((Tag::Other, end));
    }
    if let Some(after) = s.strip_prefix("</") {
        let name: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        if name.is_empty() {
            return None;
        }
        let end = s.find('>')? + 1;
        return Some((Tag::Close(name.to_ascii_lowercase()), end));
    }
    let name: String = s[1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut i = 1 + name.len();
    let mut attrs = Vec::new();
    let mut self_closing = false;
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        match bytes.get(i)? {
            b'>' => {
                i += 1;
                break;
            }
            b'/' => {
                self_closing = true;
                i += 1;
                continue;
            }
            _ => {}
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'=' | b'>' | b'/') {
            i += 1;
        }
        let attr = s[start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if bytes.get(i) == Some(&b'=') {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            match bytes.get(i) {
                Some(q @ (b'"' | b'\'')) => {
                    let close = s[i + 1..].find(*q as char)? + i + 1;
                    value = decode_entities(&s[i + 1..close]);
                    i = close + 1;
                }
                _ => {
                    let start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                    value = decode_entities(&s[start..i]);
                }
            }
        }
        if !attr.is_empty() {
            attrs.push((attr, value));
        }
        if i == start {
            i += 1;
        }
    }
    let element = Element { tag: name.to_ascii_lowercase(), attrs, children: Vec::new() };
    Some((Tag::Open { element, self_closing }, i))
}

/// `&amp;`, `&lt;`, `&#169;`, `&#x1F600;` and the common named entities.
pub fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let Some(semi) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..semi];
        let decoded = if let Some(num) = name.strip_prefix('#') {
            let code = match num.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => num.parse().ok(),
            };
            code.and_then(char::from_u32)
        } else {
            match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                "copy" => Some('©'),
                "reg" => Some('®'),
                "trade" => Some('™'),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                "hellip" => Some('…'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "times" => Some('×'),
                "middot" => Some('·'),
                "bull" => Some('•'),
                "rarr" => Some('→'),
                "larr" => Some('←'),
                "check" => Some('✓'),
                _ => None,
            }
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// What `<br>` becomes in text that is about to be collapsed.
pub const LINE_BREAK: char = '\u{2028}';

/// Runs of white space (line ends included) as one space; non-breaking
/// spaces and [`LINE_BREAK`] stay.
pub fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() && c != '\u{a0}' && c != LINE_BREAK {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(nodes: &[Node], i: usize) -> &Element {
        match &nodes[i] {
            Node::Element(e) => e,
            other => panic!("not an element: {other:?}"),
        }
    }

    #[test]
    fn readme_header() {
        let nodes = parse(
            r#"<p align="center">
  <img src="logo.png" width=120 alt='Logo &amp; name'>
  <br/>
  <b>Washi</b> &mdash; notes
</p>"#,
        );
        let p = el(&nodes, 0);
        assert_eq!(p.tag, "p");
        assert_eq!(p.align(), Some("center"));
        let img = p.children.iter().find_map(|n| match n {
            Node::Element(e) if e.tag == "img" => Some(e),
            _ => None,
        });
        let img = img.expect("img");
        assert_eq!(img.attr("src"), Some("logo.png"));
        assert_eq!(img.attr("width"), Some("120"));
        assert_eq!(img.attr("alt"), Some("Logo & name"));
        assert_eq!(p.text(), "\nWashi — notes");
    }

    #[test]
    fn tables_and_implicit_closes() {
        let nodes = parse("<table><tr><th>A<th>B<tr><td>1<td>2</table><p>one<p>two");
        let table = el(&nodes, 0);
        let rows: Vec<&Element> = table
            .children
            .iter()
            .filter_map(|n| if let Node::Element(e) = n { Some(e) } else { None })
            .collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].children.len(), 2);
        assert_eq!(rows[1].text(), "12");
        assert_eq!(el(&nodes, 1).text(), "one");
        assert_eq!(el(&nodes, 2).text(), "two");
    }

    #[test]
    fn comments_details_and_broken_markup() {
        let nodes = parse("<!-- _class: lead --><details open><summary>More</summary>x</details> a < b <i>unclosed");
        assert_eq!(nodes[0], Node::Comment("_class: lead".into()));
        let details = el(&nodes, 1);
        assert_eq!(details.attr("open"), Some(""));
        assert_eq!(el(&details.children, 0).text(), "More");
        assert!(matches!(&nodes[2], Node::Text(t) if t == " a "));
        assert!(matches!(&nodes[3], Node::Text(t) if t == "< b "));
        assert_eq!(el(&nodes, 4).text(), "unclosed");
        assert_eq!(parse_tag("<img src=\"a.png\" />").map(|(e, c)| (e.tag, c)), Some(("img".into(), false)));
        assert_eq!(parse_tag("</kbd>").map(|(e, c)| (e.tag, c)), Some(("kbd".into(), true)));
        assert_eq!(decode_entities("&lt;a&gt; &#169; &#x41; &bogus; & x"), "<a> © A &bogus; & x");
        let style = parse(r#"<div style="color: red; text-align:right">x</div>"#);
        assert_eq!(el(&style, 0).align(), Some("right"));
    }

    #[test]
    fn media_links() {
        assert_eq!(youtube_id("https://www.youtube.com/embed/dQw4w9WgXcQ?si=x"), Some("dQw4w9WgXcQ"));
        assert_eq!(youtube_id("https://youtu.be/dQw4w9WgXcQ"), Some("dQw4w9WgXcQ"));
        assert_eq!(youtube_id("https://www.youtube.com/watch?feature=a&v=abc123"), Some("abc123"));
        assert_eq!(youtube_id("https://vimeo.com/1"), None);
        let (video, _) = parse_tag("<video controls><source src=\"a.mp4\"></video>").unwrap();
        assert!(is_media(&video.tag));
        assert_eq!(media_link("https://youtu.be/xyz"), "https://www.youtube.com/watch?v=xyz");
    }
}
