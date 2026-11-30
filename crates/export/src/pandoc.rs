//! More formats through [Pandoc](https://pandoc.org), when it is installed:
//! EPUB, LaTeX, OpenDocument and RTF. Washi doesn't bundle it.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::Options;

/// Formats Pandoc writes for us: (Pandoc's name, file extension).
pub const FORMATS: &[(&str, &str)] = &[("epub", "epub"), ("latex", "tex"), ("odt", "odt"), ("rtf", "rtf")];

static EXTRA: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// A folder holding an unpacked Pandoc release (`pandoc-x.y/bin/pandoc`),
/// looked in first: the copy the app downloads for itself.
pub fn set_extra_dir(dir: PathBuf) {
    *EXTRA.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir);
}

/// The `pandoc` program: the app's own copy, then `PATH`, then where
/// Homebrew and the installer put it (an app started from the Dock doesn't
/// get the shell's `PATH`).
pub fn find() -> Option<PathBuf> {
    let own = EXTRA.lock().unwrap_or_else(|e| e.into_inner()).clone().and_then(|dir| {
        std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path().join("bin/pandoc")).find(|p| p.is_file())
    });
    if own.is_some() {
        return own;
    }
    let from_path = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).map(|d| d.join("pandoc")).collect::<Vec<_>>())
        .unwrap_or_default();
    from_path
        .into_iter()
        .chain(["/opt/homebrew/bin/pandoc", "/usr/local/bin/pandoc", "/opt/local/bin/pandoc"].map(PathBuf::from))
        .find(|p| p.is_file())
}

/// `markdown` in Pandoc format `to` (one of [`FORMATS`]).
pub fn convert(markdown: &str, options: &Options, to: &str) -> Result<Vec<u8>, String> {
    let pandoc = find().ok_or_else(|| "pandoc is not installed".to_string())?;
    let out = std::env::temp_dir().join(format!("washi-pandoc-{}.{to}", std::process::id()));
    let mut command = Command::new(pandoc);
    command
        .args(["--from", "markdown+emoji", "--to", to, "--standalone", "--output"])
        .arg(&out)
        .args(["--metadata", &format!("title={}", options.title)])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(dir) = &options.base_dir {
        command.arg("--resource-path").arg(dir).current_dir(dir);
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(markdown.as_bytes())
        .map_err(|e| e.to_string())?;
    let result = child.wait_with_output().map_err(|e| e.to_string())?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&out);
        let message = String::from_utf8_lossy(&result.stderr).trim().to_string();
        return Err(if message.is_empty() { format!("pandoc failed ({})", result.status) } else { message });
    }
    let bytes = std::fs::read(&out).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&out);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_when_installed() {
        // `WASHI_PANDOC_DIR`: a folder holding an unpacked release.
        if let Some(dir) = std::env::var_os("WASHI_PANDOC_DIR") {
            set_extra_dir(dir.into());
        }
        if find().is_none() {
            return;
        }
        let options = Options { title: "T".into(), ..Default::default() };
        let doc = "# Hi\n\nText $x^2$ and <sup>2</sup>, a note[^1].\n\n[^1]: Note.\n";
        let tex = convert(doc, &options, "latex").unwrap();
        assert!(String::from_utf8_lossy(&tex).contains("\\section"));
        assert!(convert(doc, &options, "epub").unwrap().starts_with(b"PK"));
        assert!(convert(doc, &options, "odt").unwrap().starts_with(b"PK"));
        assert!(convert(doc, &options, "rtf").unwrap().starts_with(b"{\\rtf"));
    }
}
