//! Images, diagrams and formulas for the exporters.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use base64::Engine as _;
use resvg::{tiny_skia, usvg};

/// A picture ready to embed.
pub struct Picture {
    pub bytes: Vec<u8>,
    pub kind: Kind,
    /// Size in CSS pixels (diagrams, raster images) or em (math).
    pub width: f32,
    pub height: f32,
    /// Math only: depth below the baseline, in em.
    pub depth: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Png,
    Jpeg,
    Gif,
    Svg,
    Other,
}

impl Kind {
    pub fn mime(self) -> &'static str {
        match self {
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Gif => "image/gif",
            Kind::Svg => "image/svg+xml",
            Kind::Other => "application/octet-stream",
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Gif => "gif",
            Kind::Svg => "svg",
            Kind::Other => "bin",
        }
    }
}

fn sniff(bytes: &[u8]) -> Kind {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Kind::Png
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Kind::Jpeg
    } else if bytes.starts_with(b"GIF8") {
        Kind::Gif
    } else if bytes.iter().take(512).any(|b| *b == b'<')
        && String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]).contains("<svg")
    {
        Kind::Svg
    } else {
        Kind::Other
    }
}

fn is_web(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

/// Web images of one export, fetched up front.
#[derive(Default)]
pub struct Downloads(HashMap<String, Vec<u8>>);

/// Largest image worth embedding.
const MAX_DOWNLOAD: u64 = 30 * 1024 * 1024;

impl Downloads {
    /// Fetch every web URL among `urls`, a few at a time; failures are
    /// simply missing.
    pub fn fetch(urls: impl IntoIterator<Item = String>) -> Self {
        let mut wanted: Vec<String> = urls.into_iter().map(|u| u.trim().to_string()).filter(|u| is_web(u)).collect();
        wanted.sort();
        wanted.dedup();
        if wanted.is_empty() {
            return Self::default();
        }
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .timeout_connect(Some(Duration::from_secs(8)))
            .user_agent("Washi")
            .build();
        let agent: ureq::Agent = config.into();
        let fetched = Mutex::new(HashMap::new());
        let next = Mutex::new(wanted.iter());
        std::thread::scope(|scope| {
            for _ in 0..wanted.len().min(6) {
                scope.spawn(|| {
                    loop {
                        let Some(url) = next.lock().unwrap().next() else { break };
                        let bytes = agent
                            .get(url)
                            .call()
                            .ok()
                            .and_then(|mut response| response.body_mut().with_config().limit(MAX_DOWNLOAD).read_to_vec().ok());
                        if let Some(bytes) = bytes {
                            fetched.lock().unwrap().insert(url.clone(), bytes);
                        }
                    }
                });
            }
        });
        Self(fetched.into_inner().unwrap())
    }
}

/// An image the document refers to: a local file, a `data:` URL, or a web
/// image already in `downloads`. Formats other than PNG, JPEG, GIF and SVG
/// (WebP, BMP, TIFF…) come back as PNG, which every exporter takes.
pub fn load_image(url: &str, base_dir: Option<&Path>, downloads: &Downloads) -> Option<Picture> {
    let url = url.trim();
    let bytes = if is_web(url) {
        downloads.0.get(url)?.clone()
    } else if url.len() > 5 && url[..5].eq_ignore_ascii_case("data:") {
        data_url(url)?
    } else {
        std::fs::read(note_core::paths::local_path(url, base_dir)).ok()?
    };
    picture(bytes)
}

fn picture(bytes: Vec<u8>) -> Option<Picture> {
    let kind = sniff(&bytes);
    match kind {
        Kind::Svg => {
            let (width, height) = svg_size(&bytes)?;
            Some(Picture { bytes, kind, width, height, depth: 0. })
        }
        Kind::Png | Kind::Jpeg | Kind::Gif => {
            let (w, h) = image::ImageReader::new(std::io::Cursor::new(&bytes))
                .with_guessed_format()
                .ok()?
                .into_dimensions()
                .ok()?;
            Some(Picture { bytes, kind, width: w as f32, height: h as f32, depth: 0. })
        }
        Kind::Other => {
            let img = image::load_from_memory(&bytes).ok()?;
            let mut out = std::io::Cursor::new(Vec::new());
            img.write_to(&mut out, image::ImageFormat::Png).ok()?;
            Some(Picture {
                bytes: out.into_inner(),
                kind: Kind::Png,
                width: img.width() as f32,
                height: img.height() as f32,
                depth: 0.,
            })
        }
    }
}

/// The bytes of a `data:` URL (base64 or percent-encoded).
fn data_url(url: &str) -> Option<Vec<u8>> {
    let (meta, data) = url[5..].split_once(',')?;
    if meta.to_ascii_lowercase().ends_with(";base64") {
        let clean: String = data.chars().filter(|c| !c.is_whitespace()).collect();
        base64::engine::general_purpose::STANDARD.decode(clean).ok()
    } else {
        Some(note_core::paths::percent_decode(data).into_bytes())
    }
}

/// A Mermaid diagram; documents use the light theme (printed on white),
/// dark slides the dark one.
pub fn mermaid(source: &str, dark: bool) -> Option<Picture> {
    let result = note_render::mermaid(source, dark);
    let rendered = result.as_ref().as_ref().ok()?;
    Some(Picture {
        bytes: with_script_fonts(&rendered.svg, source).into_bytes(),
        kind: Kind::Svg,
        width: rendered.width,
        height: rendered.height,
        depth: 0.,
    })
}

/// The SVG with fonts for the scripts of `text` ahead of its own, which are
/// Latin ones: each label takes the first font there is, and the characters
/// it lacks would come from whatever font has them (on iOS, boxes).
fn with_script_fonts(svg: &str, text: &str) -> String {
    let fonts: String = crate::pdf::script_fonts(text).iter().map(|f| format!("'{f}',")).collect();
    svg.replace("font-family:", &format!("font-family:{fonts}"))
}

/// Black ink for documents.
pub const BLACK: &str = "#000000";

/// LaTeX math in `color` (`#rrggbb`); sizes in em.
pub fn math(tex: &str, display: bool, color: &str) -> Option<Picture> {
    let result = note_render::math(tex, display, color);
    let rendered = result.as_ref().as_ref().ok()?;
    Some(Picture {
        bytes: rendered.svg.as_bytes().to_vec(),
        kind: Kind::Svg,
        width: rendered.width,
        height: rendered.height,
        depth: rendered.depth,
    })
}

/// Font folders the font crates don't know: on iOS and Android they look
/// for fontconfig and find nothing, and the PDF had no text at all. In the
/// iOS simulator the system lives under the runtime's root. The iOS app also
/// brings fonts of its own, in `Fonts` beside its binary: Chinese ones, as
/// iOS's PingFang keeps its outlines in a table (hvgl) the font crates can't
/// read.
pub(crate) fn extra_font_dirs() -> Vec<std::path::PathBuf> {
    if cfg!(target_os = "android") {
        return vec!["/system/fonts".into()];
    }
    if !cfg!(target_os = "ios") {
        return Vec::new();
    }
    let root = std::env::var_os("IPHONE_SIMULATOR_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|| "/".into());
    let app = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("Fonts")));
    std::iter::once(root.join("System/Library/Fonts")).chain(app).collect()
}

fn font_db() -> Arc<usvg::fontdb::Database> {
    static DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        db.load_system_fonts();
        for dir in extra_font_dirs() {
            db.load_fonts_dir(dir);
        }
        Arc::new(db)
    })
    .clone()
}

fn svg_size(bytes: &[u8]) -> Option<(f32, f32)> {
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default()).ok()?;
    let size = tree.size();
    Some((size.width(), size.height()))
}

/// Rasterize an SVG to PNG at `width_px` wide (for Word).
pub fn svg_to_png(svg: &[u8], width_px: u32) -> Option<(Vec<u8>, u32, u32)> {
    let options = usvg::Options {
        fontdb: font_db(),
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(svg, &options).ok()?;
    let size = tree.size();
    let scale = width_px as f32 / size.width().max(1.);
    let (w, h) = ((size.width() * scale).ceil() as u32, (size.height() * scale).ceil() as u32);
    let mut pixmap = tiny_skia::Pixmap::new(w.max(1), h.max(1))?;
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Some((pixmap.encode_png().ok()?, w, h))
}

/// Any picture as PNG bytes and pixel size (for Word).
pub fn to_png(picture: &Picture, svg_width_px: u32) -> Option<(Vec<u8>, u32, u32)> {
    match picture.kind {
        Kind::Svg => svg_to_png(&picture.bytes, svg_width_px),
        Kind::Png => Some((picture.bytes.clone(), picture.width as u32, picture.height as u32)),
        _ => {
            let img = image::load_from_memory(&picture.bytes).ok()?;
            let mut out = std::io::Cursor::new(Vec::new());
            img.write_to(&mut out, image::ImageFormat::Png).ok()?;
            Some((out.into_inner(), img.width(), img.height()))
        }
    }
}
