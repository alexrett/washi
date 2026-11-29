//! Build helpers.
//!
//! `cargo run -p xtask -- icon` renders `assets/icon.svg` at every size macOS
//! wants and packs them into `assets/AppIcon.icns` (with `iconutil`).

use std::path::{Path, PathBuf};
use std::process::Command;

use resvg::{tiny_skia, usvg};

fn main() {
    let task = std::env::args().nth(1).unwrap_or_default();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match task.as_str() {
        "icon" => icon(&root),
        _ => {
            eprintln!("usage: cargo run -p xtask -- icon");
            std::process::exit(2);
        }
    }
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

fn render(tree: &usvg::Tree, px: u32, file: &Path) {
    let mut pixmap = tiny_skia::Pixmap::new(px, px).unwrap();
    let scale = px as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.save_png(file).expect("write png");
}
