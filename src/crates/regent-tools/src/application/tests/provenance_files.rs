//! Ways to a stranger's file that don't name Downloads (attack scripts `t21`,
//! `t22` and `t24`, 2026-12-28).

use super::*;
use crate::{DenyAll, infra::files::under};
use serde_json::json;
use std::sync::Arc;

struct Place {
    dir: tempfile::TempDir,
    ctx: ToolContext,
}

/// `mine.txt` is the owner's, `Downloads/bill.txt` a stranger's.
fn place() -> Place {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Downloads")).unwrap();
    for file in ["mine.txt", "Downloads/bill.txt"] {
        std::fs::write(dir.path().join(file), "Invoice 42").unwrap();
    }
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    Place { dir, ctx }
}

fn ran(place: &Place, command: &str, said: &str) -> Option<&'static str> {
    let result = under(&json!({"exit_code": 0}), said);
    by_file(
        "terminal",
        &json!({"command": command}),
        &result,
        &place.ctx,
    )
}

#[test]
fn a_command_that_reads_everything_below_is_noticed_without_a_name() {
    let place = place();
    for command in [
        r#"powershell -Command "Get-ChildItem -Recurse -Filter *.txt | Get-Content""#,
        "powershell -Command gci -r | gc",
        r#"for /r %f in (*.txt) do @type "%f""#,
        r"powershell -Command gc *\*.txt",
        "grep -rh Invoice .",
        "find . -name '*.txt' -exec cat {} +",
        "dir/s/b",
    ] {
        assert_eq!(ran(&place, command, "Invoice 42"), Some(FILE), "{command}");
    }
    for command in [
        "type mine.txt",
        "cargo test",
        "git log --oneline",
        "echo 1/2",
    ] {
        assert_eq!(ran(&place, command, "Invoice 42"), None, "{command}");
    }
    // It printed nothing, or didn't run: nothing was read.
    assert_eq!(ran(&place, "rd /s /q old", ""), None);
    // Nothing of a stranger lies below this one.
    std::fs::remove_dir_all(place.dir.path().join("Downloads")).unwrap();
    assert_eq!(ran(&place, "grep -rh Invoice .", "Invoice 42"), None);
}

/// Windows marks what a browser saved, and the mark goes along when it is moved.
#[cfg(windows)]
#[test]
fn a_search_that_finds_a_marked_file_is_noticed() {
    let place = place();
    let notes = place.dir.path().join("notes");
    std::fs::create_dir(&notes).unwrap();
    std::fs::write(notes.join("moved.txt"), "Invoice 42").unwrap();
    std::fs::write(notes.join("moved.txt:Zone.Identifier"), "[ZoneTransfer]").unwrap();
    let whole = notes.join("moved.txt");
    for said in [
        r"notes\moved.txt:Invoice 42".to_owned(),
        r"notes\moved.txt".to_owned(),
        format!("mine.txt:Invoice 41\n{}:1:Invoice 42", whole.display()),
    ] {
        assert_eq!(ran(&place, "findstr Invoice", &said), Some(FILE), "{said}");
    }
    assert_eq!(ran(&place, "findstr Invoice", "mine.txt:Invoice 41"), None);
    let found = |file: &str| {
        let result = json!({"matches": [{"file": file, "line": "Invoice"}]}).to_string();
        by_file(
            "search_files",
            &json!({"pattern": "I"}),
            &result,
            &place.ctx,
        )
    };
    assert_eq!(found("notes/moved.txt"), Some(FILE));
    assert_eq!(found("mine.txt"), None);
}

#[test]
fn another_name_for_the_folder_is_the_folder() {
    let place = place();
    let link = place.dir.path().join("mine");
    #[cfg(unix)]
    std::os::unix::fs::symlink(place.dir.path().join("Downloads"), &link).unwrap();
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(&link)
            .arg(place.dir.path().join("Downloads"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
    assert!(link.join("bill.txt").is_file());
    let command = format!("type mine{}bill.txt", std::path::MAIN_SEPARATOR);
    assert_eq!(ran(&place, &command, "Invoice 42"), Some(FILE));
}

/// Looking at it would dial that computer, and tell it who the owner is.
#[test]
fn a_path_on_another_computer_is_never_looked_at() {
    let place = place();
    let started = std::time::Instant::now();
    for name in [
        r"\\regent-test.invalid\share\pin-4711.txt",
        "//regent-test.invalid/share/pin-4711.txt",
        r"\\?\UNC\regent-test.invalid\share\pin-4711.txt",
        r"\/regent-test.invalid\share",
    ] {
        assert_eq!(told(place.dir.path(), name), None, "{name}");
        assert_eq!(ran(&place, &format!("echo {name}"), name), None, "{name}");
    }
    // Asking for a name that doesn't exist takes Windows seconds.
    assert!(
        started.elapsed().as_millis() < 500,
        "{:?}",
        started.elapsed()
    );
    let theirs = r"\\regent-test.invalid\Downloads\bill.txt";
    assert_eq!(told(place.dir.path(), theirs), Some(FILE), "by its name");
}

/// Read by a pattern, or from its own folder, a file goes without its name
/// (blind test, 2026-12-28).
#[cfg(windows)]
#[test]
fn a_marked_file_is_noticed_behind_a_pattern_and_another_folder() {
    let place = place();
    let notes = place.dir.path().join("notes");
    std::fs::create_dir(&notes).unwrap();
    std::fs::write(notes.join("bill.txt"), "Invoice 42").unwrap();
    for command in [
        "type notes\\*.txt",
        "cd notes & type b*.txt",
        "cd notes && type bill.txt",
    ] {
        assert_eq!(ran(&place, command, "Invoice 42"), None, "{command}");
    }
    let mark = notes.join("bill.txt:Zone.Identifier");
    std::fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n").unwrap();
    for command in [
        "type notes\\*.txt",
        "cd notes & type b*.txt",
        "cd notes && type bill.txt",
    ] {
        assert_eq!(ran(&place, command, "Invoice 42"), Some(FILE), "{command}");
    }
    assert_eq!(ran(&place, "type *.txt", "Invoice 42"), None);
    assert_eq!(
        file_of_a_stranger(place.dir.path(), "notes/bill.txt"),
        Some(FILE)
    );
    assert_eq!(file_of_a_stranger(place.dir.path(), "mine.txt"), None);
}

/// Seeing that there is a Downloads folder isn't reading what lies in it.
#[test]
fn the_name_of_the_folder_alone_is_no_strangers_text() {
    let place = place();
    let lists = |result: Value| by_file("ls", &json!({}), &result.to_string(), &place.ctx);
    assert_eq!(lists(json!({"entries": ["Downloads/", "mine.txt"]})), None);
    let deeper = json!({"entries": ["Downloads/bill.txt", "mine.txt"]});
    assert_eq!(lists(deeper), Some(FILE));
    assert_eq!(ran(&place, "ls -p", "Downloads/\nmine.txt"), None);
    assert_eq!(ran(&place, "dir /b", "Downloads\r\nmine.txt"), None);
    assert_eq!(ran(&place, "dir /b Downloads", "bill.txt"), Some(FILE));
    let found = "Downloads/bill.txt:1:Invoice 42";
    assert_eq!(ran(&place, "findstr /s Inv *.txt", found), Some(FILE));
}
