//! Long files: a search in one, and a read that doesn't hand over all of it.
//! He read a log of 2,600 lines whole to find one, at three times the price
//! of Hermes (practice tasks, 2026-12-29).

use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::ToolContext;
use crate::infra::files::ReadFileTool;
use crate::infra::search::SearchFilesTool;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

async fn call(tool: impl ToolExecutor, dir: &Path, args: Value) -> (Value, String) {
    let ctx = ToolContext::new(dir.to_path_buf(), Arc::new(DenyAll));
    let said = tool.execute(args, &ctx).await.unwrap();
    let (about, text) = said.split_once('\n').unwrap_or((&said, ""));
    (serde_json::from_str(about).unwrap(), text.to_owned())
}

/// Lines of 40 letters, line end included, so sizes are easy to say.
fn log(lines: usize) -> String {
    (1..=lines)
        .map(|n| format!("{n:07} {:.<31}\n", ""))
        .collect()
}

/// It answered "nothing found" for a file it had never opened.
#[tokio::test]
async fn a_big_file_is_searched_when_it_is_named_and_named_when_it_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let text = format!("{}the needle\n", log(30_000));
    std::fs::write(dir.path().join("big.log"), text).unwrap();
    std::fs::write(dir.path().join("small.log"), "a needle").unwrap();

    let named = json!({"pattern": "needle", "path": "big.log"});
    let (found, _) = call(SearchFilesTool, dir.path(), named).await;
    assert_eq!(found["matches"][0]["line_number"], 30_001);
    assert_eq!(found["matches"][0]["file"], "big.log");
    assert!(found["not_searched"].is_null(), "{found}");

    let folder = json!({"pattern": "needle"});
    let (found, _) = call(SearchFilesTool, dir.path(), folder).await;
    assert_eq!(found["matches"].as_array().unwrap().len(), 1);
    assert_eq!(found["not_searched"]["over_1_mb"], json!(["big.log"]));
}

/// A line of a data file can be as long as the file.
#[tokio::test]
async fn of_an_endless_line_the_part_around_the_find_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let line = format!("{}needle{}", "é".repeat(700_000), "ü".repeat(700_000));
    std::fs::write(dir.path().join("a.json"), line).unwrap();
    let named = json!({"pattern": "needle", "path": "a.json"});
    let (found, _) = call(SearchFilesTool, dir.path(), named).await;
    let shown = found["matches"][0]["line"].as_str().unwrap();
    assert!(shown.contains("éneedleü"), "{shown}");
    assert!(shown.chars().count() < 600);
}

/// Films and databases are no text anybody searches.
#[tokio::test]
async fn a_big_file_that_is_no_text_is_not_mentioned() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("film.mp4"), vec![0; 2_000_000]).unwrap();
    let args = json!({"pattern": "x"});
    let (found, _) = call(SearchFilesTool, dir.path(), args).await;
    assert_eq!(found, json!({"matches": [], "truncated": false}));
}

/// "Nothing found" would be wrong: nobody could look.
#[tokio::test]
async fn a_named_file_that_is_no_plain_text_is_not_called_empty() {
    let dir = tempfile::tempdir().unwrap();
    let wide: Vec<u8> = "the needle"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    std::fs::write(dir.path().join("build.log"), wide).unwrap();
    let named = json!({"pattern": "needle", "path": "build.log"});
    let (said, _) = call(SearchFilesTool, dir.path(), named).await;
    assert!(said["error"].as_str().unwrap().contains("UTF-16"), "{said}");
}

#[tokio::test]
async fn a_long_file_begins_with_its_beginning_and_says_how_to_go_on() {
    let dir = tempfile::tempdir().unwrap();
    let text = log(1_500);
    std::fs::write(dir.path().join("long.log"), &text).unwrap();
    let read = |args: Value| call(ReadFileTool, dir.path(), args);

    let (about, first) = read(json!({"path": "long.log"})).await;
    assert_eq!(about["lines"], "1-300 of 1500");
    assert_eq!(first.lines().count(), 300, "whole lines only");
    let hint = about["more"].as_str().unwrap();
    assert!(hint.contains("search_files"), "{hint}");
    assert!(hint.contains("offset 301"), "{hint}");

    // What follows is all that was missing.
    let (about, second) = read(json!({"path": "long.log", "offset": 301})).await;
    assert_eq!(about["lines"], "301-1000 of 1500");
    let (about, third) = read(json!({"path": "long.log", "offset": 1_001})).await;
    assert_eq!(about["lines"], "1001-1500 of 1500");
    assert!(about["more"].is_null(), "{about}");
    assert_eq!(format!("{first}\n{second}\n{third}"), text.trim_end());
}

#[tokio::test]
async fn a_file_of_ordinary_length_comes_whole() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.rs"), log(700)).unwrap();
    let (about, text) = call(ReadFileTool, dir.path(), json!({"path": "a.rs"})).await;
    assert_eq!(about, json!({"path": "a.rs", "lines": 700}));
    assert_eq!(text, log(700));
}

/// What was asked for by its lines is given, up to the most one read holds.
#[tokio::test]
async fn a_range_is_not_cut_short() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("long.log"), log(3_000)).unwrap();
    let range = json!({"path": "long.log", "offset": 1, "limit": 600});
    let (about, text) = call(ReadFileTool, dir.path(), range).await;
    assert_eq!(about["lines"], "1-600 of 3000");
    assert!(
        about["more"].is_null(),
        "he said how much he wants: {about}"
    );
    assert_eq!(text.lines().count(), 600);

    let rest = json!({"path": "long.log", "offset": 1});
    let (about, text) = call(ReadFileTool, dir.path(), rest).await;
    assert_eq!(about["lines"], "1-700 of 3000");
    assert_eq!(text.lines().count(), 700);
    assert!(about["more"].as_str().unwrap().contains("offset 701"));
}

/// One line without an end: no whole line to stop at, and no next one.
#[tokio::test]
async fn one_endless_line_is_cut_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.json"), "é".repeat(90_000)).unwrap();
    let (about, text) = call(ReadFileTool, dir.path(), json!({"path": "a.json"})).await;
    assert_eq!(about["truncated"], true);
    assert!(about["more"].is_null(), "{about}");
    assert_eq!(text.chars().count(), 28_000);
}

/// Every result has a limit of its own, and a read said "800 lines" when it had
/// cut off the last of them.
#[tokio::test]
async fn the_longest_read_is_not_cut_again() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("long.log"), log(3_000)).unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    for args in [
        r#"{"path": "long.log", "offset": 1}"#,
        r#"{"path": "long.log"}"#,
    ] {
        let said = crate::core_catalog()
            .dispatch("read_file", args, &ctx)
            .await;
        assert!(!said.contains("[truncated"), "{args}");
        assert!(said.contains("read on from offset"), "{args}");
    }
}
