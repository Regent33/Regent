//! What the Library can take in, and what it refuses, without a network.

use super::{LARGEST_PAGE, read_source, web_page};
use pdf::pdf;
use std::io::Write;
use std::path::{Path, PathBuf};

#[path = "../../../../tests/fixtures/pdf.rs"]
mod pdf;

fn write(dir: &Path, name: &str, bytes: &[u8]) -> String {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_string_lossy().into_owned()
}

fn office(dir: &Path, name: &str, part: &str, xml: &str) -> PathBuf {
    let path = dir.join(name);
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file(part, options).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();
    zip.finish().unwrap();
    path
}

#[tokio::test]
async fn every_kind_of_file_is_kept_as_it_is_and_read() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let says = "The ferry leaves at nine";
    let word = format!("<w:document><w:p><w:t>{says}</w:t></w:p></w:document>");
    let slide = format!("<p:sld><a:p><a:t>{says}</a:t></a:p></p:sld>");
    let page = format!("<html><p hidden>unseen</p><p>{says}</p><script>x()</script></html>");
    office(d, "a.docx", "word/document.xml", &word);
    office(d, "b.pptx", "ppt/slides/slide1.xml", &slide);
    write(d, "c.pdf", &pdf(says));
    write(d, "d.html", page.as_bytes());
    write(d, "E.MD", format!("# Ferry\n{says}\u{200B}\n").as_bytes());
    write(d, "f.txt", says.as_bytes());
    for (file, name) in [
        ("a.docx", "a.docx"),
        ("b.pptx", "b.pptx"),
        ("c.pdf", "c.pdf"),
        ("d.html", "d.html"),
        ("E.MD", "E.md"),
        ("f.txt", "f.txt"),
    ] {
        let path = d.join(file);
        let source = read_source(&path.to_string_lossy()).await.unwrap();
        assert_eq!(source.name, name);
        assert!(source.text.contains(says), "{file}: {}", source.text);
        assert!(!source.text.contains("unseen") && !source.text.contains('\u{200B}'));
        assert_eq!(source.bytes, std::fs::read(&path).unwrap(), "{file}");
    }
}

#[tokio::test]
async fn what_it_cannot_read_is_said_plainly() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    for (path, why) in [
        (write(d, "a.exe", b"MZ"), "use md, txt"),
        (write(d, "b.txt", b"caf\xe9"), "not UTF-8"),
        (write(d, "c.md", b"  \n"), "no text found"),
        (write(d, "d.docx", b"not a zip"), "archive"),
        (write(d, "e.pdf", b"%PDF-1.4 broken"), ""),
        (
            d.join("missing.md").to_string_lossy().into_owned(),
            "can't open",
        ),
        (d.to_string_lossy().into_owned(), "is not a file"),
    ] {
        let error = read_source(&path).await.unwrap_err();
        assert!(error.contains(why), "{path}: {error}");
    }
}

/// The checks are `web_fetch`'s own: an address inside the house is refused.
#[tokio::test]
async fn an_address_goes_through_the_address_checks() {
    for address in [
        "http://127.0.0.1:9/x",
        "HTTPS://192.168.1.1/",
        "http://169.254.169.254/latest",
    ] {
        let error = read_source(address).await.unwrap_err();
        assert!(error.contains("private address"), "{address}: {error}");
    }
}

#[test]
fn a_web_page_is_named_after_its_address() {
    let html = b"<html><title>Ferries</title><p>Leaves at nine</p></html>".to_vec();
    let address = "https://ferries.example/cebu/../times?day=1#top";
    let (name, bytes, text) = web_page(address, (200, html.clone())).unwrap();
    assert_eq!(name, "ferries.example cebu .. times day=1 top.html");
    assert_eq!(bytes, html);
    assert_eq!(text, "Ferries Leaves at nine");

    for (answer, why) in [
        ((404, html), "404"),
        ((200, b"%PDF-1.4".to_vec()), "is a file"),
        ((200, vec![b'a'; LARGEST_PAGE]), "larger"),
    ] {
        assert!(web_page(address, answer).unwrap_err().contains(why));
    }
}
