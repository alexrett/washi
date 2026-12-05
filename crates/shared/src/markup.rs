//! Markdown for links and pictures, and pictures as files next to a note.

use std::path::{Path, PathBuf};

/// The `<img>` tag `source` is made of, if that is all it is.
pub fn lone_img(source: &str) -> Option<note_core::html::Element> {
    let source = source.trim();
    if !source.to_ascii_lowercase().starts_with("<img") || source[1..].contains('<') {
        return None;
    }
    note_core::html::parse_tag(source).filter(|(tag, closing)| tag.tag == "img" && !closing).map(|(tag, _)| tag)
}

/// `<img src alt width>`: a picture with a size (as GitHub reads it).
pub fn img_tag(url: &str, alt: &str, width: &str) -> String {
    let attr = |v: &str| v.replace('&', "&amp;").replace('"', "&quot;");
    format!("<img src=\"{}\" alt=\"{}\" width=\"{}\">", attr(url), attr(alt), attr(width))
}

/// `![alt](url "title")`, with what Markdown needs escaped.
pub fn image_markdown(url: &str, alt: &str, title: Option<&str>) -> String {
    let title = title
        .filter(|t| !t.is_empty())
        .map(|t| format!(" \"{}\"", t.replace('"', "\\\"")))
        .unwrap_or_default();
    format!("![{}]({}{title})", escape_text(alt), destination(url))
}

/// Link text with Markdown's brackets escaped.
pub fn escape_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]")
}

/// A link destination: in `<…>` when it has spaces or parentheses.
pub fn destination(url: &str) -> String {
    if url.contains([' ', '(', ')', '<', '>']) {
        format!("<{}>", url.replace('<', "%3C").replace('>', "%3E"))
    } else {
        url.to_string()
    }
}

/// Pictures the page can show.
pub fn is_picture(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .is_some_and(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "tif" | "tiff" | "ico"))
}

/// `file` relative to the folder `dir` (`../x/y.png`), `/` separated.
pub fn relative_link(dir: &Path, file: &Path) -> String {
    let from: Vec<_> = dir.components().collect();
    let to: Vec<_> = file.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    if common == 0 {
        return file.to_string_lossy().into_owned();
    }
    let mut parts: Vec<String> = std::iter::repeat_n("..".to_string(), from.len() - common).collect();
    parts.extend(to[common..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned()));
    parts.join("/")
}

/// `dir/name`, or `dir/name-2.ext` and so on when that is taken.
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(name);
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| dir.join(format!("{stem}-{n}{ext}")))
        .find(|p| !p.exists())
        .unwrap_or(candidate)
}

/// Write picture bytes into `dir` (made if missing) under a fresh
/// `image-<time>.<ext>` name; returns the file.
pub fn save_picture(dir: &Path, bytes: &[u8], ext: &str) -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    std::fs::create_dir_all(dir)?;
    let file = unique_path(dir, &format!("image-{stamp}.{ext}"));
    note_core::fsio::write_atomic(&file, bytes)?;
    Ok(file)
}

/// Download the web picture at `url` into the folder `dir`; returns the
/// file written. Blocks: call off the main thread.
pub fn download_picture(url: &str, dir: &Path) -> Result<PathBuf, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(60)))
        .user_agent(concat!("Washi/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(|e| e.to_string())?;
    let kind = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let bytes = response.body_mut().with_config().limit(50 << 20).read_to_vec().map_err(|e| e.to_string())?;
    // A name from the address, with an extension from the type if it lacks one.
    let last = url.split(['?', '#']).next().unwrap_or(url).trim_end_matches('/').rsplit('/').next().unwrap_or("picture");
    let mut name: String = last
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '-' })
        .collect();
    if name.is_empty() || name.starts_with('.') {
        name = format!("picture{name}");
    }
    if !is_picture(Path::new(&name)) {
        let ext = match kind.split(';').next().unwrap_or_default().trim() {
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            "image/svg+xml" => "svg",
            _ => "png",
        };
        name = format!("{name}.{ext}");
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let target = unique_path(dir, &name);
    note_core::fsio::write_atomic(&target, &bytes).map_err(|e| e.to_string())?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_markdown_escapes() {
        assert_eq!(image_markdown("a.png", "Logo", None), "![Logo](a.png)");
        assert_eq!(image_markdown("my pic.png", "a [b]", Some("T \"x\"")), "![a \\[b\\]](<my pic.png> \"T \\\"x\\\"\")");
    }

    #[test]
    fn relative_links() {
        assert_eq!(relative_link(Path::new("/a/b"), Path::new("/a/b/c.png")), "c.png");
        assert_eq!(relative_link(Path::new("/a/b"), Path::new("/a/x/c.png")), "../x/c.png");
    }
}
