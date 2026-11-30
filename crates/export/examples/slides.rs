//! Render a Markdown file's slides to PNGs: `slides <file.md> <out dir>`.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = std::path::Path::new(&args[1]);
    let out = std::path::Path::new(&args[2]);
    let markdown = std::fs::read_to_string(path).unwrap();
    let options = note_export::Options {
        base_dir: path.parent().map(|p| p.to_path_buf()),
        title: "deck".into(),
        ..Default::default()
    };
    let started = std::time::Instant::now();
    let deck = note_export::slides::compile(&markdown, &options).unwrap();
    eprintln!("compiled {} slides in {:?}", deck.len(), started.elapsed());
    for i in 0..deck.len() {
        let t = std::time::Instant::now();
        let image = deck.render(i, 1280).unwrap();
        image.save(out.join(format!("{:02}.png", i + 1))).unwrap();
        eprintln!("slide {} in {:?}; notes: {:?}", i + 1, t.elapsed(), deck.notes[i]);
    }
}
