//! Image references in Markdown documents, resolved to files.

use std::path::{Path, PathBuf};

/// The file an image reference points to.
pub fn local_path(reference: &str, dir: Option<&Path>) -> PathBuf {
    let s = reference
        .strip_prefix("file://localhost")
        .or_else(|| reference.strip_prefix("file://"))
        .unwrap_or(reference);
    let decoded = percent_decode(s);
    if let Some(rest) = decoded.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    let path = PathBuf::from(&decoded);
    match dir {
        Some(dir) if path.is_relative() => dir.join(path),
        _ => path,
    }
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push(h * 16 + l);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

