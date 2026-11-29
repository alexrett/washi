//! Where a document's images come from: paths relative to the document's
//! folder (as Typora writes them), `~/`, `file://`, percent-encoded names,
//! `data:` URLs and web URLs.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use base64::Engine as _;
use gpui_kit::{Image, ImageFormat, ImageSource, SharedUri};

/// A resolver for `BlockEditor::image_source`, for a document in `dir`
/// (`None` for an untitled document: relative paths then stay relative).
pub fn resolver(dir: Option<PathBuf>) -> impl Fn(&SharedUri) -> ImageSource + Send + Sync + 'static {
    move |uri| resolve(uri, dir.as_deref())
}

pub fn resolve(uri: &SharedUri, dir: Option<&Path>) -> ImageSource {
    let raw: &str = uri.as_ref();
    let s = raw.trim().trim_start_matches('<').trim_end_matches('>');
    let lower = s.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return uri.clone().into();
    }
    if lower.starts_with("data:") {
        return match data_url(s) {
            Some(image) => ImageSource::Image(image),
            None => uri.clone().into(),
        };
    }
    local_path(s, dir).into()
}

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

fn percent_decode(s: &str) -> String {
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

/// Decode a base64 `data:` image, once per distinct URL.
fn data_url(url: &str) -> Option<Arc<Image>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Image>>>> = OnceLock::new();
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let key = hasher.finish();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(image) = cache.lock().ok()?.get(&key) {
        return Some(image.clone());
    }
    let (meta, payload) = url.strip_prefix("data:")?.split_once(',')?;
    let mime = meta.split(';').next()?.to_ascii_lowercase();
    let format = match mime.as_str() {
        "image/png" => ImageFormat::Png,
        "image/jpeg" | "image/jpg" => ImageFormat::Jpeg,
        "image/gif" => ImageFormat::Gif,
        "image/webp" => ImageFormat::Webp,
        "image/svg+xml" => ImageFormat::Svg,
        "image/bmp" => ImageFormat::Bmp,
        "image/tiff" => ImageFormat::Tiff,
        _ => return None,
    };
    let bytes = if meta.ends_with(";base64") {
        base64::engine::general_purpose::STANDARD
            .decode(payload.trim())
            .ok()?
    } else {
        percent_decode(payload).into_bytes()
    };
    let image = Arc::new(Image::from_bytes(format, bytes));
    if let Ok(mut map) = cache.lock() {
        if map.len() > 64 {
            map.clear();
        }
        map.insert(key, image.clone());
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_and_encoded_paths() {
        let dir = Path::new("/notes/Проекты");
        assert_eq!(local_path("assets/a%20b.png", Some(dir)), PathBuf::from("/notes/Проекты/assets/a b.png"));
        assert_eq!(local_path("./img.png", Some(dir)), PathBuf::from("/notes/Проекты/./img.png"));
        assert_eq!(local_path("/abs/x.png", Some(dir)), PathBuf::from("/abs/x.png"));
        assert_eq!(local_path("file:///abs/%D0%AF.png", Some(dir)), PathBuf::from("/abs/Я.png"));
        assert_eq!(local_path("rel.png", None), PathBuf::from("rel.png"));
        assert_eq!(percent_decode("100%"), "100%");
    }

    #[test]
    fn data_urls() {
        // 1×1 transparent PNG.
        let url = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
        assert!(data_url(url).is_some());
        assert!(data_url("data:text/plain;base64,aGk=").is_none());
    }
}
