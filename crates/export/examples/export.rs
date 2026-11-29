//! `cargo run -p note-export --example export -- note.md out/`
//! writes out/note.html, out/note.docx and out/note.pdf.
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let input = PathBuf::from(args.next().expect("input .md"));
    let out = PathBuf::from(args.next().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out).unwrap();
    let markdown = std::fs::read_to_string(&input).unwrap();
    let stem = input.file_stem().unwrap().to_string_lossy().into_owned();
    let options = note_export::Options {
        base_dir: input.parent().map(PathBuf::from),
        title: stem.clone(),
        ..Default::default()
    };
    let t = std::time::Instant::now();
    std::fs::write(out.join(format!("{stem}.html")), note_export::to_html(&markdown, &options)).unwrap();
    println!("html {:?}", t.elapsed());
    let t = std::time::Instant::now();
    match note_export::to_docx(&markdown, &options) {
        Ok(bytes) => std::fs::write(out.join(format!("{stem}.docx")), bytes).unwrap(),
        Err(e) => eprintln!("docx: {e}"),
    }
    println!("docx {:?}", t.elapsed());
    let t = std::time::Instant::now();
    match note_export::to_pdf(&markdown, &options) {
        Ok(bytes) => std::fs::write(out.join(format!("{stem}.pdf")), bytes).unwrap(),
        Err(e) => eprintln!("pdf: {e}"),
    }
    println!("pdf {:?}", t.elapsed());
}
