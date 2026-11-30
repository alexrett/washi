//! What kind of file a path holds: Markdown (the WYSIWYG editor), other
//! text (source view only, so HTML or JSON is never rewritten as Markdown),
//! or binary (not opened).

use std::path::Path;

/// Extensions edited as Markdown. Plain `.txt` too: it reads as Markdown
/// and source-preserving saves keep it as written.
pub const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mkd", "mkdn", "mdwn", "txt"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileKind {
    Markdown(String),
    /// Text that isn't Markdown, with the language to highlight it as.
    Text { text: String, language: &'static str },
    Binary,
}

pub fn is_markdown_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| MARKDOWN_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Sort file contents by `path`'s extension and by what the bytes are.
pub fn classify(path: &Path, bytes: Vec<u8>) -> FileKind {
    let Some(text) = decode(bytes) else {
        return FileKind::Binary;
    };
    if is_markdown_path(path) {
        FileKind::Markdown(text)
    } else {
        FileKind::Text {
            text,
            language: language_for(path),
        }
    }
}

/// UTF-8 without NUL bytes is text; anything else is treated as binary.
fn decode(bytes: Vec<u8>) -> Option<String> {
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// The highlighter's name for a file's language; "text" when unknown.
pub fn language_for(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" | "xhtml" | "xml" | "svg" | "plist" => "html",
        "css" | "scss" => "css",
        "js" | "mjs" | "cjs" | "jsx" => "javascript",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "tsx",
        "json" | "jsonc" | "json5" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "rs" => "rust",
        "py" => "python",
        "rb" => "ruby",
        "go" => "go",
        "sh" | "bash" | "zsh" => "bash",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "cpp",
        "cs" => "csharp",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "swift" => "swift",
        "php" => "php",
        "sql" => "sql",
        "lua" => "lua",
        "diff" | "patch" => "diff",
        _ => "text",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_files() {
        let md = classify(Path::new("a/Notes.MD"), b"# Hi".to_vec());
        assert_eq!(md, FileKind::Markdown("# Hi".into()));
        let html = classify(Path::new("page.html"), b"<p>x</p>".to_vec());
        assert_eq!(
            html,
            FileKind::Text {
                text: "<p>x</p>".into(),
                language: "html"
            }
        );
        let plain = classify(Path::new("LICENSE"), b"MIT".to_vec());
        assert!(matches!(plain, FileKind::Text { language: "text", .. }));
        // PNG header, NUL bytes, invalid UTF-8: all binary, whatever the name.
        assert_eq!(classify(Path::new("x.png"), b"\x89PNG\r\n\x1a\n\0\0".to_vec()), FileKind::Binary);
        assert_eq!(classify(Path::new("x.md"), b"a\0b".to_vec()), FileKind::Binary);
        assert_eq!(classify(Path::new("x.txt"), vec![0xff, 0xfe, 0x41]), FileKind::Binary);
    }
}
