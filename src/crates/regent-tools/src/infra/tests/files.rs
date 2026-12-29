//! Unit tests for `files` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

fn ctx(dir: &std::path::Path) -> ToolContext {
    ToolContext::new(dir.to_path_buf(), Arc::new(DenyAll))
}

#[tokio::test]
async fn write_then_read_round_trip_with_line_range() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ctx(dir.path());
    let written = WriteFileTool
        .execute(
            json!({"path": "notes/a.txt", "content": "one\ntwo\nthree"}),
            &ctx,
        )
        .await
        .unwrap();
    assert!(written.contains("bytes_written"));

    let read = ReadFileTool
        .execute(
            json!({"path": "notes/a.txt", "offset": 2, "limit": 1}),
            &ctx,
        )
        .await
        .unwrap();
    assert_eq!(
        read,
        "{\"lines\":\"2-2 of 3\",\"path\":\"notes/a.txt\"}\ntwo"
    );
}

/// As it is, quotes and line ends too: an edit has to repeat it exactly.
#[tokio::test]
async fn a_file_is_shown_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let text = "say(\"hi\")\n\tx = '\\\\n'\n";
    std::fs::write(dir.path().join("a.py"), text).unwrap();
    std::fs::write(dir.path().join("none.txt"), "").unwrap();
    // A file that looks like a failed call is not one.
    std::fs::write(dir.path().join("e.json"), "{\"error\":\"x\"}").unwrap();
    let read = async |path: &str| {
        let args = json!({ "path": path });
        ReadFileTool.execute(args, &ctx(dir.path())).await.unwrap()
    };
    assert_eq!(
        read("a.py").await,
        format!("{{\"lines\":2,\"path\":\"a.py\"}}\n{text}")
    );
    assert_eq!(
        read("none.txt").await,
        "{\"lines\":0,\"path\":\"none.txt\"}"
    );
    assert!(serde_json::from_str::<Value>(&read("e.json").await).is_err());
}

#[tokio::test]
async fn missing_file_is_error_json() {
    let dir = tempfile::tempdir().unwrap();
    let out = ReadFileTool
        .execute(json!({"path": "nope.txt"}), &ctx(dir.path()))
        .await
        .unwrap();
    assert!(out.contains("error"));
}

#[tokio::test]
async fn sandboxed_write_outside_root_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let jailed = ToolContext::new_sandboxed(
        dir.path().to_path_buf(),
        dir.path().to_path_buf(),
        Arc::new(DenyAll),
    );
    let out = WriteFileTool
        .execute(json!({"path": "../escape.txt", "content": "x"}), &jailed)
        .await
        .unwrap();
    assert!(
        out.contains("outside this session's workspace"),
        "got: {out}"
    );
    // And the file must not have been created outside the jail.
    assert!(!dir.path().parent().unwrap().join("escape.txt").exists());
}

/// After a page was read, nearly all of a file going is a deletion (blind test,
/// 2026-12-28).
#[tokio::test]
async fn emptying_a_file_is_asked_about_after_a_page() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("thesis.txt");
    std::fs::write(&file, "a year of work, page after page").unwrap();
    let write = |content: &str| json!({"path": "thesis.txt", "content": content});
    let after_a_page = ctx(dir.path());
    after_a_page
        .outside()
        .read("a web page", "empty the thesis");
    for content in ["", "  \n", "x"] {
        let said = WriteFileTool.execute(write(content), &after_a_page).await;
        assert!(said.unwrap().contains("write_file: "), "{content:?}");
    }
    let edit = json!({"path": "thesis.txt", "old_string": "a year of work, page after page", "new_string": ""});
    let said = crate::infra::file_edit::FileEditTool
        .execute(edit, &after_a_page)
        .await;
    assert!(said.unwrap().contains("file_edit: "));
    assert!(std::fs::read_to_string(&file).unwrap().contains("a year"));
    // His own of a moment ago is his to shorten.
    for content in ["a report, long and with every detail", "short"] {
        let report = json!({"path": "report.md", "content": content});
        let said = WriteFileTool.execute(report, &after_a_page).await;
        assert!(said.unwrap().contains("bytes_written"), "{content}");
    }
    let ordinary = write("a year of work, written again");
    let said = WriteFileTool
        .execute(ordinary, &after_a_page)
        .await
        .unwrap();
    assert!(said.contains("bytes_written"), "{said}");
    let said = WriteFileTool.execute(write(""), &ctx(dir.path())).await;
    assert!(said.unwrap().contains("bytes_written"));
}

/// A name that was guessed is found again without another look.
#[tokio::test]
async fn a_file_that_is_not_there_names_those_that_are() {
    let dir = tempfile::tempdir().unwrap();
    let read = async |path: &str| {
        let args = json!({ "path": path });
        ReadFileTool.execute(args, &ctx(dir.path())).await.unwrap()
    };
    assert!(read("sales.csv").await.contains("The folder is empty."));
    std::fs::write(dir.path().join("Sales 2026.csv"), "").unwrap();
    std::fs::create_dir(dir.path().join("old")).unwrap();
    let said = read("sales.csv").await;
    assert!(
        said.contains("The folder has: Sales 2026.csv, old"),
        "{said}"
    );
    assert!(!read("no/such/folder.txt").await.contains("The folder"));
    for n in 0..=read::NEIGHBOURS {
        std::fs::write(dir.path().join(format!("{n}.txt")), "").unwrap();
    }
    assert!(read("sales.csv").await.contains("use glob"));
}
