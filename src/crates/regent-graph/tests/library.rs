//! The Library (second brain): what adding a source does to the folder, from
//! the model's answer to the files a person opens in Obsidian.

use regent_graph::library::{Draft, Library, Source};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const DAY: &str = "2026-12-23";

fn source(name: &str, text: &str) -> Source {
    Source {
        name: name.to_owned(),
        from: format!("C:/notes/{name}"),
        bytes: text.as_bytes().to_vec(),
        text: text.to_owned(),
    }
}

fn draft(title: &str, claims: &[&str], links: &[&str]) -> Draft {
    let owned = |items: &[&str]| items.iter().map(|i| (*i).to_owned()).collect();
    Draft {
        title: title.to_owned(),
        claims: owned(claims),
        links: owned(links),
    }
}

/// Every file of the Library with its content, to compare before and after.
fn everything(home: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for folder in ["library", "library/pages", "library/sources"] {
        for entry in fs::read_dir(home.join(folder)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if entry.file_type().unwrap().is_file() && name != ".lock" {
                files.push((format!("{folder}/{name}"), fs::read(entry.path()).unwrap()));
            }
        }
    }
    files.sort();
    files
}

fn read(home: &Path, file: &str) -> String {
    fs::read_to_string(home.join("library").join(file)).unwrap()
}

/// Two sources, the second one about a page the first one made.
fn ferry_and_prices(home: &Path) -> Library {
    let library = Library::at(home);
    let ferry = [
        draft("Ferry to Cebu", &["The ferry leaves at nine."], &["Cebu"]),
        draft("Cebu", &["Cebu is an island."], &["Nowhere"]),
    ];
    library
        .add(&source("ferry.md", "times"), &ferry, DAY)
        .unwrap();
    let prices = [draft("ferry to cebu", &["A ticket costs 500 pesos."], &[])];
    library
        .add(&source("prices.txt", "prices"), &prices, DAY)
        .unwrap();
    library
}

#[test]
fn a_source_makes_linked_pages_and_each_claim_names_it() {
    let home = TempDir::new().unwrap();
    ferry_and_prices(home.path());
    assert_eq!(
        read(home.path(), "pages/Ferry to Cebu.md"),
        "# Ferry to Cebu\n\n\
         - The ferry leaves at nine. ([[sources/ferry.md|ferry.md]])\n\
         - See also [[pages/Cebu|Cebu]] ([[sources/ferry.md|ferry.md]])\n\
         - A ticket costs 500 pesos. ([[sources/prices.txt|prices.txt]])\n"
    );
    assert_eq!(read(home.path(), "sources/ferry.md"), "times");
}

/// Obsidian reads a link as a path from the folder that was opened.
#[test]
fn every_link_leads_to_a_file() {
    let home = TempDir::new().unwrap();
    ferry_and_prices(home.path());
    let mut links = 0;
    for (file, bytes) in everything(home.path()) {
        let text = String::from_utf8(bytes).unwrap();
        for link in text.split("[[").skip(1) {
            let target = link.split('|').next().unwrap();
            let target = match target.starts_with("pages/") {
                true => format!("{target}.md"),
                false => target.to_owned(),
            };
            let path = home.path().join("library").join(&target);
            assert!(path.is_file(), "{file} links to {target}");
            links += 1;
        }
    }
    assert!(links > 8, "{links}");
}

#[test]
fn the_index_lists_every_page_and_source_and_the_log_only_grows() {
    let home = TempDir::new().unwrap();
    ferry_and_prices(home.path());
    let index = read(home.path(), "index.md");
    for line in [
        "- [[pages/Cebu|Cebu]]: Cebu is an island. ([[sources/ferry.md|ferry.md]])",
        "- [[pages/Ferry to Cebu|Ferry to Cebu]]: The ferry leaves at nine. \
         ([[sources/ferry.md|ferry.md]])",
        "- [[sources/prices.txt|prices.txt]]",
    ] {
        assert!(index.lines().any(|l| l == line), "{line}\n---\n{index}");
    }
    let log = read(home.path(), "log.md");
    let lines: Vec<&str> = log.lines().filter(|l| l.starts_with("- ")).collect();
    assert_eq!(lines.len(), 2, "{log}");
    assert!(lines[0].starts_with("- 2026-12-23: [[sources/ferry.md|ferry.md]]"));
    assert!(
        lines[1].contains("[[pages/Ferry to Cebu|Ferry to Cebu]]"),
        "{log}"
    );
}

#[test]
fn a_question_that_needs_two_sources_finds_both() {
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    let found = library
        .search("When does the ferry leave, and what does a ticket cost?")
        .unwrap();
    let named: Vec<_> = found
        .iter()
        .map(|f| (&*f.claim, f.source.as_deref()))
        .collect();
    for (claim, source) in [
        ("The ferry leaves at nine.", "ferry.md"),
        ("A ticket costs 500 pesos.", "prices.txt"),
    ] {
        assert!(named.contains(&(claim, Some(source))), "{named:?}");
    }
    assert!(library.search("zeppelin").unwrap().is_empty());
}

#[test]
fn a_source_already_there_is_recognized_by_its_content() {
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    assert_eq!(
        library.holds(b"times").unwrap().as_deref(),
        Some("ferry.md")
    );
    assert_eq!(library.holds(b"other").unwrap(), None);
    // The same name with other content is another source; the first one stays.
    let newer = [draft("Cebu", &["Cebu has a bridge."], &[])];
    let added = library
        .add(&source("ferry.md", "other"), &newer, DAY)
        .unwrap();
    assert_eq!(added.source, "ferry (2).md");
    assert_eq!(read(home.path(), "sources/ferry.md"), "times");
}

#[test]
fn what_a_person_wrote_on_a_page_stays() {
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    let path = home.path().join("library/pages/Cebu.md");
    fs::write(&path, "# Cebu\r\nMy own note.\r\n").unwrap();
    let more = [draft("Cebu", &["Cebu has a bridge."], &[])];
    library.add(&source("b.md", "b"), &more, DAY).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# Cebu\nMy own note.\n\n- Cebu has a bridge. ([[sources/b.md|b.md]])\n"
    );
}

/// Stopped halfway (a crash), the pages are there and the source isn't.
/// Adding it again must not say everything twice.
#[test]
fn a_source_added_again_after_a_crash_replaces_only_its_own_lines() {
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    fs::remove_file(home.path().join("library/sources/prices.txt")).unwrap();
    let prices = [draft("Ferry to Cebu", &["A ticket is 500 pesos."], &[])];
    library
        .add(&source("prices.txt", "prices"), &prices, DAY)
        .unwrap();
    let page = read(home.path(), "pages/Ferry to Cebu.md");
    assert!(
        page.contains("leaves at nine") && page.contains("is 500 pesos"),
        "{page}"
    );
    assert!(!page.contains("costs 500"), "{page}");
}

#[test]
fn a_write_that_fails_leaves_the_library_as_it_was() {
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    // A folder where a page should go.
    fs::create_dir(home.path().join("library/pages/Zebu.md")).unwrap();
    let before = everything(home.path());
    let drafts = [
        draft("Cebu", &["Changed."], &[]),
        draft("New", &["New."], &[]),
        draft("Zebu", &["A zebu is a cow."], &[]),
    ];
    let failed = library.add(&source("zebu.md", "z"), &drafts, DAY);
    assert!(failed.is_err());
    assert_eq!(everything(home.path()), before);
}

/// The log is written after the pages: they are put back.
#[cfg(windows)]
#[test]
fn a_file_another_program_holds_puts_the_pages_back() {
    use std::os::windows::fs::OpenOptionsExt;
    const SHARE_READ: u32 = 1;
    let home = TempDir::new().unwrap();
    let library = ferry_and_prices(home.path());
    let before = everything(home.path());
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(home.path().join("library/log.md"))
        .unwrap();
    let drafts = [
        draft("Cebu", &["Changed."], &[]),
        draft("New", &["New."], &[]),
    ];
    let failed = library.add(&source("zebu.md", "z"), &drafts, DAY);
    assert!(failed.is_err());
    drop(held);
    assert_eq!(everything(home.path()), before);
}
