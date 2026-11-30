//! Where a link in a document leads: a web page, a heading of the same
//! document, or a file (another note, a picture, a folder), resolved
//! against the document's folder.

use std::path::{Path, PathBuf};

use crate::paths::{local_path, percent_decode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Anything with a scheme (`https:`, `mailto:`…) but `file:`.
    Web(String),
    /// `#heading` in the same document.
    Heading(String),
    /// A file or folder, with an optional `#heading` in it.
    File { path: PathBuf, heading: Option<String> },
}

/// Resolve `url` written in a document that lives in `dir` (`None`: not
/// saved yet; relative paths then stay relative).
///
/// A file link without an extension that doesn't exist as written gets
/// `.md`, as in other note apps: `[Ideas](ideas)` opens `ideas.md`.
pub fn resolve(url: &str, dir: Option<&Path>) -> Target {
    let url = url.trim();
    let url = url.strip_prefix('<').and_then(|u| u.strip_suffix('>')).unwrap_or(url);
    if let Some(heading) = url.strip_prefix('#') {
        return Target::Heading(percent_decode(heading));
    }
    if has_scheme(url) && !url.to_ascii_lowercase().starts_with("file:") {
        return Target::Web(url.to_string());
    }
    let (file, heading) = match url.split_once('#') {
        Some((file, heading)) => (file, Some(percent_decode(heading)).filter(|h| !h.is_empty())),
        None => (url, None),
    };
    let mut path = local_path(file, dir);
    if path.extension().is_none() && !path.exists() {
        let with_md = path.with_extension("md");
        if with_md.exists() || dir.is_none() {
            path = with_md;
        }
    }
    Target::File { path, heading }
}

/// `scheme:` per RFC 3986 (letters first); a one-letter scheme is a
/// Windows drive, not a scheme.
fn has_scheme(url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else { return false };
    scheme.len() > 1
        && scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// A heading's anchor, as GitHub and Washi's HTML export make it:
/// lowercase letters and digits, words joined by `-`.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if (c.is_whitespace() || c == '-' || c == '_') && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "section".into() } else { out }
}

/// Whether `#anchor` points at a heading with this text (by its slug, or
/// the text itself).
pub fn is_heading(anchor: &str, heading: &str) -> bool {
    slug(anchor) == slug(heading)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_and_headings() {
        assert_eq!(resolve("https://x.org/a#b", None), Target::Web("https://x.org/a#b".into()));
        assert_eq!(resolve("mailto:a@b.c", None), Target::Web("mailto:a@b.c".into()));
        assert_eq!(resolve("#Мой%20раздел", None), Target::Heading("Мой раздел".into()));
        assert!(is_heading("мой-раздел", "Мой раздел!"));
        assert!(is_heading("Мой раздел", "Мой  раздел"));
        assert!(!is_heading("другой", "Мой раздел"));
    }

    #[test]
    fn files_resolve_against_the_folder() {
        let dir = std::env::temp_dir().join(format!("nw-links-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("ideas.md"), "# Ideas").unwrap();
        std::fs::write(dir.join("sub/plan b.md"), "").unwrap();
        std::fs::write(dir.join("LICENSE"), "").unwrap();

        let file = |path: PathBuf, heading: Option<&str>| Target::File { path, heading: heading.map(str::to_string) };
        assert_eq!(resolve("sub/plan%20b.md#Шаг-2", Some(&dir)), file(dir.join("sub/plan b.md"), Some("Шаг-2")));
        assert_eq!(resolve("<sub/plan b.md>", Some(&dir)), file(dir.join("sub/plan b.md"), None));
        assert_eq!(resolve("ideas", Some(&dir)), file(dir.join("ideas.md"), None), ".md added");
        assert_eq!(resolve("LICENSE", Some(&dir)), file(dir.join("LICENSE"), None), "an existing file stays");
        assert_eq!(resolve("sub", Some(&dir)), file(dir.join("sub"), None), "a folder stays");
        assert_eq!(resolve("../x.md", Some(&dir.join("sub"))), file(dir.join("sub/../x.md"), None));
        let abs = dir.join("ideas.md");
        assert_eq!(resolve(&format!("file://{}", abs.display()), None), file(abs.clone(), None));
        assert_eq!(resolve("C:/notes/a.md", None), file(PathBuf::from("C:/notes/a.md"), None), "a drive is no scheme");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
