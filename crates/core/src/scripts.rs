//! Pandoc's superscript `^x^` and subscript `~x~`: where they are in a
//! line, and the Markdown for exports (as `<sup>` / `<sub>`).

use std::ops::Range;

/// Byte ranges of `^x^` (with `mark` `^`) or `~x~` (`~`, never `~~`) in
/// `text`: something between the marks, without spaces.
pub fn find(text: &str, mark: char) -> Vec<Range<usize>> {
    let marks: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| {
            *c == mark
                && !text[..*i].ends_with('\\')
                // `~~` is strikethrough, `[^1]` a footnote.
                && !(mark == '~' && (text[..*i].ends_with('~') || text[i + 1..].starts_with('~')))
                && !(mark == '^' && text[..*i].ends_with('['))
        })
        .map(|(i, _)| i)
        .collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k + 1 < marks.len() {
        let (a, b) = (marks[k], marks[k + 1]);
        let inner = &text[a + 1..b];
        if !inner.is_empty() && !inner.chars().any(char::is_whitespace) && !inner.contains('\u{FFFC}') {
            out.push(a..b + 1);
            k += 2;
        } else {
            k += 1;
        }
    }
    out
}

/// `^x^` → `<sup>x</sup>` and, with `sub`, `~x~` → `<sub>x</sub>`, outside
/// code, for exports.
pub fn expand(markdown: &str, sup: bool, sub: bool) -> String {
    if !sup && !sub {
        return markdown.to_string();
    }
    let mut out = String::with_capacity(markdown.len());
    let mut fence: Option<String> = None;
    for line in markdown.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(marker) = &fence {
            if trimmed.starts_with(marker.as_str()) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(trimmed[..3].to_string());
            out.push_str(line);
            continue;
        }
        let mut in_code = false;
        for (i, part) in line.split('`').enumerate() {
            if i > 0 {
                out.push('`');
                in_code = !in_code;
            }
            if in_code {
                out.push_str(part);
                continue;
            }
            let mut text = part.to_string();
            for (mark, tag, on) in [('^', "sup", sup), ('~', "sub", sub)] {
                if !on {
                    continue;
                }
                let mut next = String::with_capacity(text.len());
                let mut last = 0;
                for range in find(&text, mark) {
                    next.push_str(&text[last..range.start]);
                    next.push_str(&format!("<{tag}>{}</{tag}>", &text[range.start + 1..range.end - 1]));
                    last = range.end;
                }
                next.push_str(&text[last..]);
                text = next;
            }
            out.push_str(&text);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_scripts() {
        let t = "E = mc^2^ and 2^10^, note[^1] and H~2~O but ~~gone~~ and a ^b c^";
        let sup: Vec<&str> = find(t, '^').into_iter().map(|r| &t[r]).collect();
        assert_eq!(sup, vec!["^2^", "^10^"]);
        let sub: Vec<&str> = find(t, '~').into_iter().map(|r| &t[r]).collect();
        assert_eq!(sub, vec!["~2~"]);
        assert_eq!(expand("x^2^ `y^2^`\n", true, false), "x<sup>2</sup> `y^2^`\n");
        assert_eq!(expand("H~2~O ~~no~~\n", true, true), "H<sub>2</sub>O ~~no~~\n");
        assert_eq!(expand("H~2~O\n", true, false), "H~2~O\n");
    }
}
