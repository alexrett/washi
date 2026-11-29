//! Print the canonical form of Markdown read from a file or stdin:
//! `cargo run -p editor --example canon -- file.md`
fn main() {
    let src = match std::env::args().nth(1) {
        Some(path) => std::fs::read_to_string(path).expect("read file"),
        None => std::io::read_to_string(std::io::stdin()).expect("read stdin"),
    };
    print!("{}", markdown_editor::canonicalize(&src));
}
