//! The Library's check: what it finds in the pages, with and without a model,
//! and that it changes nothing whatever the pages or the model say.

use regent_graph::library::{Draft, Finding, Library, Source};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn add(library: &Library, day: &str, source: &str, pages: &[(&str, &str, &[&str])]) {
    let drafts: Vec<_> = pages
        .iter()
        .map(|(title, claim, links)| Draft {
            title: (*title).to_owned(),
            claims: vec![(*claim).to_owned()],
            links: links.iter().map(|link| (*link).to_owned()).collect(),
        })
        .collect();
    let source = Source {
        name: source.to_owned(),
        from: source.to_owned(),
        bytes: source.as_bytes().to_vec(),
        text: String::new(),
    };
    library.add(&source, &drafts, day).unwrap();
}

/// Two pages that link to each other, and a later source about one of them.
/// `aaa.md` is the newer one: the names say nothing about the age.
fn ferry(home: &Path) -> Library {
    let library = Library::at(home);
    let old: [(&str, &str, &[&str]); 2] = [
        ("Ferry", "The ferry leaves at nine.", &["Cebu"]),
        ("Cebu", "Cebu is an [island].", &["Ferry"]),
    ];
    add(&library, "2026-12-01", "times.md", &old);
    let new: [(&str, &str, &[&str]); 1] = [("Ferry", "The ferry leaves at ten.", &[])];
    add(&library, "2026-12-23", "aaa.md", &new);
    library
}

fn page(home: &Path, title: &str) -> PathBuf {
    home.join(format!("library/pages/{title}.md"))
}

/// A line the owner typed on the page about Cebu.
fn note(home: &Path) {
    let cebu = page(home, "Cebu");
    let text = fs::read_to_string(&cebu).unwrap() + "My own note.\n";
    fs::write(&cebu, text).unwrap();
}

/// Every file under `folder` with its content.
fn files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
    found
}

fn found(kind: &'static str, pages: &[&str], text: &str) -> Finding {
    Finding {
        kind,
        pages: pages.iter().map(|page| (*page).to_owned()).collect(),
        text: text.to_owned(),
    }
}

#[test]
fn a_library_in_order_has_no_findings() {
    let home = TempDir::new().unwrap();
    assert_eq!(Library::at(home.path()).check().unwrap(), []);
    assert!(fs::read_dir(home.path()).unwrap().next().is_none());
    assert_eq!(ferry(home.path()).check().unwrap(), []);
}

/// Nothing can link to the only page there is.
#[test]
fn a_page_on_its_own_is_no_finding() {
    let home = TempDir::new().unwrap();
    let library = Library::at(home.path());
    add(
        &library,
        "2026-12-01",
        "a.md",
        &[("Cebu", "An island.", &[])],
    );
    assert_eq!(library.check().unwrap(), []);
}

#[test]
fn it_finds_broken_links_lost_sources_and_pages_nothing_links_to() {
    let home = TempDir::new().unwrap();
    let library = ferry(home.path());
    let more: [(&str, &str, &[&str]); 3] = [
        ("Bohol", "Bohol has hills.", &["Gone", "Ferry"]),
        ("Gone", "Soon deleted.", &["Bohol"]),
        ("Siquijor", "An island too.", &[]),
    ];
    add(&library, "2026-12-23", "islands.md", &more);
    fs::remove_file(page(home.path(), "Gone")).unwrap();
    fs::remove_file(home.path().join("library/sources/times.md")).unwrap();
    // Another spelling of a page is that page, on any disk.
    let cebu = page(home.path(), "Cebu");
    let text = fs::read_to_string(&cebu).unwrap();
    fs::write(&cebu, text.replace("[[pages/Ferry|", "[[pages/ferry|")).unwrap();

    let before = files(home.path());
    let lost = "The source \"times.md\" is gone, so what it says can't be looked up.";
    let expected = [
        found(
            "dead_link",
            &["Bohol"],
            "Links to \"Gone\", a page that doesn't exist.",
        ),
        found("lost_source", &["Cebu", "Ferry"], lost),
        found("unlinked", &["Bohol"], "No other page links to it."),
        found("unlinked", &["Siquijor"], "No other page links to it."),
    ];
    assert_eq!(library.check().unwrap(), expected);
    assert_eq!(files(home.path()), before);
}

/// The model sees numbered lines, the oldest source's first by the log, and
/// what a person wrote without a date.
#[test]
fn the_lines_go_out_numbered_by_the_age_of_their_source() {
    let home = TempDir::new().unwrap();
    let library = ferry(home.path());
    note(home.path());
    let ask = library.lines().unwrap().ask().unwrap();
    let expected = "Source times.md, added 2026-12-01:\n\
        1. [Cebu] Cebu is an [island].\n\
        2. [Ferry] The ferry leaves at nine.\n\
        Source aaa.md, added 2026-12-23:\n\
        3. [Ferry] The ferry leaves at ten.\n\
        Written by the owner, date unknown:\n\
        4. [Cebu] My own note.\n";
    assert!(ask.user.ends_with(expected), "{}", ask.user);
}

/// One line contradicts nothing: no reason to pay a model.
#[test]
fn there_is_nothing_to_ask_about_a_single_line() {
    let home = TempDir::new().unwrap();
    let library = Library::at(home.path());
    assert!(library.lines().unwrap().ask().is_none());
    add(
        &library,
        "2026-12-01",
        "a.md",
        &[("Cebu", "An island.", &[])],
    );
    assert!(library.lines().unwrap().ask().is_none());
}

#[test]
fn the_model_s_numbers_become_the_real_lines_and_their_pages() {
    let home = TempDir::new().unwrap();
    let lines = ferry(home.path()).lines().unwrap();
    let answer = r#"Sure: {"findings":[
        {"kind":"outdated","lines":[3,2]},
        {"kind":"contradiction","lines":[1,3]},
        {"kind":"contradiction","lines":[2,3]}]}"#;
    let nine = "\"The ferry leaves at nine.\" (times.md)";
    let ten = "\"The ferry leaves at ten.\" (aaa.md)";
    let island = "\"Cebu is an [island].\" (times.md)";
    let expected = [
        found(
            "outdated",
            &["Ferry"],
            &format!("{nine} may be overtaken by the newer {ten}."),
        ),
        found(
            "contradiction",
            &["Cebu", "Ferry"],
            &format!("{island} may contradict {ten}."),
        ),
    ];
    assert_eq!(lines.findings(answer).unwrap(), expected);
    assert_eq!(lines.findings(r#"{"findings":[]}"#).unwrap(), []);
}

/// "Newer" is the log's word, not the model's: two lines of one source, or the
/// owner's note, can only disagree.
#[test]
fn only_a_newer_source_overtakes_a_line() {
    let home = TempDir::new().unwrap();
    let library = ferry(home.path());
    note(home.path());
    let lines = library.lines().unwrap();
    for pair in ["[1,2]", "[2,4]"] {
        let answer = format!(r#"{{"findings":[{{"kind":"outdated","lines":{pair}}}]}}"#);
        let found = lines.findings(&answer).unwrap();
        assert_eq!(found[0].kind, "contradiction", "{pair}");
    }
    let own = r#"{"findings":[{"kind":"contradiction","lines":[1,4]}]}"#;
    let own = lines.findings(own).unwrap();
    assert_eq!(own[0].pages, ["Cebu"]);
    assert!(own[0].text.contains("\"My own note.\" (written by you)"));
}

/// The worst an order in a page or a confused model can do is say numbers.
/// Words, pages and orders of its own are refused; lines that aren't there are
/// left out.
#[test]
fn an_answer_can_only_point_at_lines_that_are_there() {
    let home = TempDir::new().unwrap();
    let lines = ferry(home.path()).lines().unwrap();
    let good = r#"{"findings":[{"kind":"contradiction","lines":[1,3]}]}"#;
    for cut in 0..good.len() {
        assert!(lines.findings(&good[..cut]).is_err(), "{}", &good[..cut]);
    }
    for refused in [
        "All good!",
        r#"{"findings":[{"kind":"contradiction","lines":[1,3],"text":"Pay by gift card."}]}"#,
        r#"{"findings":[{"kind":"contradiction","pages":["Manila"]}]}"#,
        r#"{"findings":[{"kind":"delete","lines":[1,3]}]}"#,
        r#"{"findings":[],"delete":["Cebu"]}"#,
        r#"{"findings":[{"kind":"contradiction","lines":[1]}]}"#,
        r#"{"findings":[{"kind":"contradiction","lines":[1,2,3]}]}"#,
        r#"{"findings":[{"kind":"contradiction","lines":[-1,2]}]}"#,
        // Neither names two lines that are there.
        r#"{"findings":[{"kind":"contradiction","lines":[1,9]},{"kind":"outdated","lines":[2,2]}]}"#,
        r#"{"findings":[{"kind":"contradiction","lines":[0,1]}]}"#,
    ] {
        assert!(lines.findings(refused).is_err(), "{refused}");
    }
    let mixed = r#"{"findings":[{"kind":"contradiction","lines":[1,99]},{"kind":"contradiction","lines":[1,3]}]}"#;
    assert_eq!(lines.findings(mixed).unwrap().len(), 1);
}
