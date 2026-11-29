//! Compile a .typ file to PDF with system fonts (for experiments).
use typst_as_lib::{TypstEngine, typst_kit_options::TypstKitFontOptions};
fn main() {
    let mut a = std::env::args().skip(1);
    let (src, out) = (a.next().unwrap(), a.next().unwrap());
    let engine = TypstEngine::builder()
        .with_static_source_file_resolver([("main.typ", std::fs::read_to_string(src).unwrap())])
        .search_fonts_with(TypstKitFontOptions::default().include_system_fonts(true))
        .build();
    let doc = engine.compile("main.typ").output.expect("compile");
    std::fs::write(out, typst_pdf::pdf(&doc, &Default::default()).unwrap()).unwrap();
}
