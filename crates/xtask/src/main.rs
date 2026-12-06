//! Build helpers.
//!
//! `cargo run -p xtask -- icon` renders `assets/icon.svg` at every size macOS
//! wants and packs them into `assets/AppIcon.icns` (with `iconutil`).
//!
//! `cargo run -p xtask -- ico` packs the same picture at the sizes Windows
//! wants into `assets/icon.ico`, which `washi.exe` carries.
//!
//! `cargo run -p xtask -- msix-assets` renders the logos the Microsoft Store
//! package needs into `packaging/windows/msix/Assets`.
//!
//! `cargo run -p xtask -- lproj <Resources dir>` writes a `<lang>.lproj`
//! per UI language, so macOS lists the app's languages, localizes its own
//! menu items in them and names our document types in Finder.

use std::path::{Path, PathBuf};
use std::process::Command;

use resvg::{tiny_skia, usvg};

fn main() {
    let task = std::env::args().nth(1).unwrap_or_default();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match task.as_str() {
        "icon" => icon(&root),
        "ico" => ico(&root),
        "msix-assets" => msix_assets(&root),
        "lproj" => {
            let resources = std::env::args().nth(2).expect("usage: xtask lproj <Resources dir>");
            lproj(&root, Path::new(&resources));
        }
        _ => {
            eprintln!("usage: cargo run -p xtask -- icon | ico | msix-assets | lproj <Resources dir>");
            std::process::exit(2);
        }
    }
}

/// Info.plist names (the English text is the key) → their text keys.
const PLIST_TEXTS: &[(&str, &str)] =
    &[("Markdown Document", "plist.markdown_document"), ("Folder", "plist.folder")];

fn lproj(root: &Path, resources: &Path) {
    let locales = root.join("crates/l10n/locales");
    let mut codes = Vec::new();
    for entry in std::fs::read_dir(&locales).expect("locales") {
        let path = entry.unwrap().path();
        let Some(code) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let texts: std::collections::HashMap<String, String> =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).expect("locale JSON");
        let dir = resources.join(format!("{code}.lproj"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut strings = String::new();
        for (english, key) in PLIST_TEXTS {
            let text = texts.get(*key).map(String::as_str).unwrap_or(english);
            let quote = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            strings.push_str(&format!("\"{}\" = \"{}\";\n", quote(english), quote(text)));
        }
        std::fs::write(dir.join("InfoPlist.strings"), strings).unwrap();
        codes.push(code);
    }
    codes.sort();
    // For Info.plist's CFBundleLocalizations.
    println!("{}", codes.join(" "));
}

fn icon(root: &Path) {
    let svg = std::fs::read(root.join("assets/icon.svg")).expect("assets/icon.svg");
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("valid SVG");
    let iconset: PathBuf = std::env::temp_dir().join("AppIcon.iconset");
    let _ = std::fs::remove_dir_all(&iconset);
    std::fs::create_dir_all(&iconset).unwrap();
    for points in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            let px = points * scale;
            let suffix = if scale == 2 { "@2x" } else { "" };
            let file = iconset.join(format!("icon_{points}x{points}{suffix}.png"));
            render(&tree, px, &file);
        }
    }
    render(&tree, 1024, &root.join("assets/icon.png"));
    let status = Command::new("iconutil")
        .args(["-c", "icns", "-o"])
        .arg(root.join("assets/AppIcon.icns"))
        .arg(&iconset)
        .status()
        .expect("iconutil");
    assert!(status.success(), "iconutil failed");
    let _ = std::fs::remove_dir_all(&iconset);
    println!("assets/AppIcon.icns");
}

/// A Windows icon: PNG images (Vista and later read those) from 16 to 256 px.
fn ico(root: &Path) {
    let svg = std::fs::read(root.join("assets/icon.svg")).expect("assets/icon.svg");
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("valid SVG");
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let images: Vec<Vec<u8>> = sizes.iter().map(|&px| pixmap(&tree, px).encode_png().expect("png")).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&px, png) in sizes.iter().zip(&images) {
        let side = if px >= 256 { 0 } else { px as u8 };
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for png in &images {
        out.extend_from_slice(png);
    }
    std::fs::write(root.join("assets/icon.ico"), out).expect("write assets/icon.ico");
    println!("assets/icon.ico");
}

/// The Store package's logos (`packaging/windows/msix/AppxManifest.xml`
/// names them without qualifiers; `resources.pri` picks the file). The
/// rounded tile is drawn larger than in the macOS icon, whose empty margin
/// would make it look small next to other Windows icons; tiles on the Start
/// menu keep a margin, as Windows' own do.
fn msix_assets(root: &Path) {
    let svg = std::fs::read(root.join("assets/icon.svg")).expect("assets/icon.svg");
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).expect("valid SVG");
    let dir = root.join("packaging/windows/msix/Assets");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let scales = [100u32, 125, 150, 200, 400];
    let mut files = 0;
    let mut write = |name: String, px: u32, fill: f32| {
        tile(&tree, px, fill).save_png(dir.join(&name)).expect("write png");
        files += 1;
    };
    // (logo, size at 100 %, share of the image the tile fills)
    for (logo, size, fill) in [("Square44x44Logo", 44, 0.92), ("Square150x150Logo", 150, 0.66), ("StoreLogo", 50, 0.92)] {
        for scale in scales {
            write(format!("{logo}.scale-{scale}.png"), size * scale / 100, fill);
        }
    }
    // The taskbar, Start's app list and Explorer ask for exact sizes (and
    // scale the nearest). The tile has its own background, so the unplated
    // form (no accent-coloured plate behind it) is the same picture.
    for px in [16u32, 24, 32, 48, 256] {
        for form in ["", "_altform-unplated"] {
            write(format!("Square44x44Logo.targetsize-{px}{form}.png"), px, 0.92);
        }
    }
    println!("{files} files in packaging/windows/msix/Assets");
}

/// The icon at `px` square, its rounded tile (824 of the drawing's 1024
/// units) filling `fill` of the width.
fn tile(tree: &usvg::Tree, px: u32, fill: f32) -> tiny_skia::Pixmap {
    let mut pixmap = tiny_skia::Pixmap::new(px, px).unwrap();
    let scale = px as f32 * fill / 824.0;
    let shift = px as f32 / 2.0 - 512.0 * scale;
    resvg::render(tree, tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, shift, shift), &mut pixmap.as_mut());
    pixmap
}

fn pixmap(tree: &usvg::Tree, px: u32) -> tiny_skia::Pixmap {
    let mut pixmap = tiny_skia::Pixmap::new(px, px).unwrap();
    let scale = px as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap
}

fn render(tree: &usvg::Tree, px: u32, file: &Path) {
    let mut pixmap = tiny_skia::Pixmap::new(px, px).unwrap();
    let scale = px as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.save_png(file).expect("write png");
}
