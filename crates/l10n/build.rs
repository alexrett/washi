//! Embed every `locales/<code>.json`, so adding a language is adding a file.

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut codes: Vec<String> = std::fs::read_dir(&dir)
        .expect("locales dir")
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            println!("cargo:rerun-if-changed={}", e.path().display());
            name.strip_suffix(".json").map(str::to_string)
        })
        .collect();
    codes.sort();
    let mut out = String::from("pub(crate) const CATALOGS: &[(&str, &str)] = &[\n");
    for code in codes {
        let path = dir.join(format!("{code}.json"));
        writeln!(out, "    ({code:?}, include_str!({:?})),", path.display().to_string()).unwrap();
    }
    out.push_str("];\n");
    let dest = Path::new(&std::env::var("OUT_DIR").unwrap()).join("catalogs.rs");
    std::fs::write(dest, out).unwrap();
}
