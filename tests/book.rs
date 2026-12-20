use crowbook::Book;
use std::io;

#[test]
fn test_book() {
    let mut book = Book::new();
    book.load_file(&format!(
        "{}/{}",
        env!("CARGO_MANIFEST_DIR"),
        "tests/test.book"
    ))
    .unwrap();
    book.render_format_to("html", &mut io::sink()).unwrap();
    book.render_format_to("tex", &mut io::sink()).unwrap();
}

#[test]
fn book_example() {
    let mut book = Book::new();
    book.load_file(&format!("{}/{}", env!("CARGO_MANIFEST_DIR"), "guide.book"))
        .unwrap();
    book.render_format_to("html", &mut io::sink()).unwrap();
    book.render_format_to("tex", &mut io::sink()).unwrap();
}

#[cfg(feature = "binary")]
#[test]
fn epub_images_use_chapter_directory_unless_overridden() {
    use std::fs;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::create_dir(root.join("chapters")).unwrap();
    fs::create_dir(root.join("art")).unwrap();
    let image = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#;
    fs::write(root.join("art/square.svg"), image).unwrap();
    fs::write(root.join("cover.svg"), image).unwrap();
    let chapter = root.join("chapters/one.md");
    let config = root.join("test.book");
    let metadata = "title: Example\nauthor: Example\ncover: cover.svg\n";

    for (setting, source) in [
        ("", "../art/square.svg"),
        ("resources.base_path.images: .\n", "art/square.svg"),
    ] {
        fs::write(&chapter, format!("# One\n\n![Square]({source})\n")).unwrap();
        fs::write(&config, format!("{metadata}{setting}+ ./chapters/one.md\n")).unwrap();
        let mut book = Book::new();
        book.load_file(&config).unwrap();
        book.render_format_to("epub", &mut Vec::new()).unwrap();
    }
}
