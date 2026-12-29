//! The `regent-artifact` scheme: which files it gives out, in what pieces, and
//! to whom.

use super::{resolve, respond, Asked};
use crate::create_path::{tests::link, Refusal};
use std::path::Path;
use tauri::http::Response;

const APP: &str = "http://tauri.localhost";
const DECK: &str = "/chat/pitch/my%20deck%20%C3%A9.pptx";

fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let run = home.path().join("artifacts/chat/pitch");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(run.join("my deck é.pptx"), b"0123456789").unwrap();
    std::fs::write(run.join("page.html"), "<script>1</script>").unwrap();
    std::fs::write(run.join("empty.txt"), "").unwrap();
    std::fs::write(run.join(".spec.json"), "{}").unwrap();
    std::fs::write(home.path().join("outside.txt"), "outside").unwrap();
    home
}

fn get(home: &Path, path: &str, range: Option<&str>, origin: Option<&str>) -> Response<Vec<u8>> {
    let uri = format!("http://regent-artifact.localhost{path}");
    respond(home, "GET", &uri, &Asked { range, origin })
}

fn says(response: &Response<Vec<u8>>, name: &str) -> Option<String> {
    let value = response.headers().get(name)?;
    Some(value.to_str().unwrap().to_owned())
}

#[test]
fn a_file_regent_made_is_found_by_its_name() {
    let h = home();
    assert!(resolve(h.path(), DECK).unwrap().is_file());
    let answer = get(h.path(), DECK, None, Some(APP));
    assert_eq!((answer.status().as_u16(), answer.body().len()), (200, 10));
    // Both forms of the address, as Windows and the other systems give it.
    let other = "regent-artifact://localhost/chat/pitch/empty.txt";
    let empty = respond(h.path(), "GET", other, &Asked::default());
    assert_eq!((empty.status().as_u16(), empty.body().len()), (200, 0));
}

#[test]
fn nothing_outside_the_folder_and_no_hidden_file_is_given_out() {
    let h = home();
    for path in [
        "/../outside.txt",
        "/%2e%2e/outside.txt",
        "/chat/..%2f..%2foutside.txt",
        "/chat/..%5c..%5coutside.txt",
        "/chat/pitch/.spec.json",
        "/C:/Windows/win.ini",
        "//server/share/x",
        "/chat/pitch/page.html:stream",
        "/chat//pitch/page.html",
        "/",
        "",
    ] {
        assert_eq!(resolve(h.path(), path), Err(Refusal::Forbidden), "{path}");
        let answer = get(h.path(), path, None, Some(APP));
        assert_eq!(answer.status().as_u16(), 403, "{path}");
        assert_eq!(answer.body(), b"not allowed");
    }
    for path in ["/chat/pitch", "/chat/pitch/gone.pdf"] {
        assert_eq!(resolve(h.path(), path), Err(Refusal::NotFound), "{path}");
    }
}

#[test]
fn a_link_that_leads_out_is_refused() {
    let h = home();
    if !link(&h.path().join("artifacts/out"), h.path(), true) {
        eprintln!("skipped: this machine cannot make symbolic links or junctions");
        return;
    }
    let out = resolve(h.path(), "/out/outside.txt");
    assert_eq!(out, Err(Refusal::Forbidden));
}

#[test]
fn a_part_can_be_asked_for_in_the_address_or_the_header() {
    let h = home();
    let in_address = format!("{DECK}?part=2-5");
    for (path, range) in [(in_address.as_str(), None), (DECK, Some("bytes=2-5"))] {
        let answer = get(h.path(), path, range, Some(APP));
        assert_eq!(answer.status().as_u16(), 206);
        assert_eq!(answer.body(), b"2345");
        let part = says(&answer, "content-range");
        assert_eq!(part.as_deref(), Some("bytes 2-5/10"));
    }
    let beyond = get(h.path(), &format!("{DECK}?part=10-19"), None, None);
    assert_eq!(beyond.status().as_u16(), 416);
    // Words that are no range are no reason to fail.
    let odd = get(h.path(), &format!("{DECK}?part=x"), None, None);
    assert_eq!((odd.status().as_u16(), odd.body().len()), (200, 10));
}

#[test]
fn a_long_film_is_never_read_whole() {
    let h = home();
    let film = std::fs::File::create(h.path().join("artifacts/film.mov")).unwrap();
    film.set_len(4 << 30).unwrap();
    for range in [None, Some("bytes=0-")] {
        let answer = get(h.path(), "/film.mov", range, None);
        assert_eq!(answer.status().as_u16(), 206);
        assert_eq!(answer.body().len(), 8 << 20);
        assert_eq!(says(&answer, "content-type").as_deref(), Some("video/mp4"));
    }
    let uri = "http://regent-artifact.localhost/film.mov";
    let head = respond(h.path(), "HEAD", uri, &Asked::default());
    assert!(head.body().is_empty());
    assert_eq!(says(&head, "content-length").as_deref(), Some("4294967296"));
}

#[test]
fn only_the_app_reads_and_nothing_runs() {
    let h = home();
    let page = "/chat/pitch/page.html";
    let allowed = |origin| {
        let answer = get(h.path(), page, None, origin);
        says(&answer, "access-control-allow-origin")
    };
    for own in [APP, "tauri://localhost", "http://localhost:3000"] {
        assert_eq!(allowed(Some(own)).as_deref(), Some(own));
    }
    for other in [
        None,
        Some("null"),
        Some("http://regent-create.localhost"),
        Some("https://www.youtube-nocookie.com"),
        Some("http://tauri.localhost.example"),
    ] {
        assert_eq!(allowed(other), None, "{other:?}");
    }
    let answer = get(h.path(), page, None, Some(APP));
    let policy = says(&answer, "content-security-policy").unwrap();
    assert!(policy.starts_with("default-src 'none'; sandbox;"));
    assert!(policy.ends_with("frame-ancestors 'none'"), "{policy}");
    let sniff = says(&answer, "x-content-type-options");
    assert_eq!(sniff.as_deref(), Some("nosniff"));
    let uri = format!("http://regent-artifact.localhost{page}");
    for method in ["POST", "PUT", "DELETE"] {
        let answer = respond(h.path(), method, &uri, &Asked::default());
        assert_eq!(answer.status().as_u16(), 405, "{method}");
    }
}
