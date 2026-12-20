use crowbook::Book;
#[cfg(feature = "binary")]
use std::fs;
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
fn epub_with_percent_encoded_image_path() {
    let root = tempfile::tempdir().unwrap();
    let images = root.path().join("assets%20");
    fs::create_dir(&images).unwrap();
    fs::write(
        images.join("插圖 file.svg"),
        "<svg xmlns='http://www.w3.org/2000/svg'/>",
    )
    .unwrap();
    fs::write(
        root.path().join("chapter.md"),
        "# Chapter\n\n![Image](%E6%8F%92%E5%9C%96%20file.svg)",
    )
    .unwrap();
    let config = root.path().join("test.book");
    fs::write(
        &config,
        "title: Test\nepub.version: 3\nresources.base_path.images: assets%20\n+ chapter.md\n",
    )
    .unwrap();

    let mut book = Book::new();
    book.load_file(config).unwrap();
    book.render_format_to("epub", &mut io::sink()).unwrap();
}
