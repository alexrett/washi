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

/// A `[[note]]`, `[[note#Heading]]` or `[[note|shown text]]` link, as in
/// Obsidian and other note apps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WikiLink {
    /// The note's name or path, without `.md`.
    pub target: String,
    pub heading: Option<String>,
    pub alias: Option<String>,
}

impl WikiLink {
    fn parse(inner: &str) -> Option<Self> {
        let (link, alias) = match inner.split_once('|') {
            Some((link, alias)) => (link, Some(alias.trim().to_string()).filter(|a| !a.is_empty())),
            None => (inner, None),
        };
        let (target, heading) = match link.split_once('#') {
            Some((target, heading)) => (target, Some(heading.trim().to_string()).filter(|h| !h.is_empty())),
            None => (link, None),
        };
        let target = target.trim().to_string();
        (!target.is_empty() || heading.is_some()).then_some(Self { target, heading, alias })
    }

    /// What it shows: the alias, else the note (and heading) as written.
    pub fn text(&self) -> String {
        if let Some(alias) = &self.alias {
            return alias.clone();
        }
        match (&self.target, &self.heading) {
            (t, Some(h)) if t.is_empty() => h.clone(),
            (t, Some(h)) => format!("{t} › {h}"),
            (t, None) => t.clone(),
        }
    }

    /// As a Markdown link destination: `note.md#heading`, spaces encoded.
    pub fn url(&self) -> String {
        let mut url = String::new();
        if !self.target.is_empty() {
            url.push_str(&self.target.replace(' ', "%20"));
            if Path::new(&self.target).extension().is_none() {
                url.push_str(".md");
            }
        }
        if let Some(heading) = &self.heading {
            url.push('#');
            url.push_str(&slug(heading));
        }
        url
    }
}

/// The wiki links in a line of text: byte ranges of `[[…]]` and what they say.
pub fn wiki_links(text: &str) -> Vec<(std::ops::Range<usize>, WikiLink)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find("[[") {
        let start = from + open;
        let Some(close) = text[start + 2..].find("]]") else { break };
        let inner = &text[start + 2..start + 2 + close];
        let end = start + 2 + close + 2;
        if !inner.contains(['[', ']', '\n']) && let Some(link) = WikiLink::parse(inner) {
            out.push((start..end, link));
            from = end;
        } else {
            from = start + 2;
        }
    }
    out
}

/// The note a wiki link names: a path from `dir` (the document's folder) if
/// it has one, else a note with that name in `dir`, then anywhere under
/// `root` (the open folder). Names match ignoring case.
pub fn find_note(target: &str, dir: Option<&Path>, root: Option<&Path>) -> Option<PathBuf> {
    let with_md = |p: PathBuf| if p.extension().is_none() { p.with_extension("md") } else { p };
    if let Some(dir) = dir {
        let direct = with_md(dir.join(target));
        if direct.is_file() {
            return Some(direct);
        }
    }
    let name = Path::new(target).file_name()?.to_string_lossy().to_lowercase();
    let wanted = |p: &Path| {
        p.file_stem().is_some_and(|s| s.to_string_lossy().to_lowercase() == name)
            || p.file_name().is_some_and(|s| s.to_string_lossy().to_lowercase() == name)
    };
    for folder in [dir, root].into_iter().flatten() {
        if let Some(found) = crate::search::notes_in(folder, 20_000).into_iter().find(|p| wanted(p)) {
            return Some(found);
        }
    }
    None
}

/// Make the note a wiki link names, in `dir`: `target.md` (folders in the
/// name are made too) holding a heading with its name. Never overwrites.
pub fn new_note_path(dir: &Path, target: &str) -> Result<PathBuf, String> {
    let relative = Path::new(target);
    if relative.is_absolute() || relative.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err(format!("{target}: not a note name"));
    }
    let mut path = dir.join(relative);
    if path.extension().is_none() {
        path.set_extension("md");
    }
    if path.exists() {
        return Ok(path);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let name = relative.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, format!("# {name}\n\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// `[[note]]` written as `[note](note.md)` for exports, outside code.
pub fn expand_wiki_links(markdown: &str) -> String {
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
        // Outside inline code spans only.
        let mut rest = line;
        let mut in_code = false;
        while !rest.is_empty() {
            let tick = rest.find('`').unwrap_or(rest.len());
            let (part, after) = rest.split_at(tick);
            if in_code {
                out.push_str(part);
            } else {
                let mut last = 0;
                for (range, link) in wiki_links(part) {
                    out.push_str(&part[last..range.start]);
                    let text = link.text().replace('[', "\\[").replace(']', "\\]");
                    out.push_str(&format!("[{text}]({})", link.url()));
                    last = range.end;
                }
                out.push_str(&part[last..]);
            }
            if after.is_empty() {
                break;
            }
            out.push('`');
            rest = &after[1..];
            in_code = !in_code;
        }
    }
    out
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

    #[test]
    fn wiki_links_parse_and_expand() {
        let found = wiki_links("See [[Plan]], [[ideas/Big one#Step 2|the step]] and [[#Top]].");
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].1.target, "Plan");
        assert_eq!(found[1].1.url(), "ideas/Big%20one.md#step-2");
        assert_eq!(found[1].1.text(), "the step");
        assert_eq!(found[2].1.url(), "#top");
        assert!(wiki_links("[[]] and [[a").is_empty());
        let md = "Go to [[Plan]] or `[[code]]`.\n\n```\n[[fenced]]\n```\n";
        assert_eq!(expand_wiki_links(md), "Go to [Plan](Plan.md) or `[[code]]`.\n\n```\n[[fenced]]\n```\n");
    }

    #[test]
    fn find_notes_by_name() {
        let dir = std::env::temp_dir().join(format!("washi-wiki-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("deep/er")).unwrap();
        std::fs::write(dir.join("deep/er/Ideas.md"), "x").unwrap();
        std::fs::write(dir.join("here.md"), "x").unwrap();
        assert_eq!(find_note("here", Some(&dir), None), Some(dir.join("here.md")));
        assert_eq!(find_note("ideas", Some(&dir), Some(&dir)), Some(dir.join("deep/er/Ideas.md")));
        assert_eq!(find_note("nothing", Some(&dir), Some(&dir)), None);
        let made = new_note_path(&dir, "new/Idea").unwrap();
        assert_eq!(std::fs::read_to_string(&made).unwrap(), "# Idea\n\n");
        assert!(new_note_path(&dir, "../escape").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
