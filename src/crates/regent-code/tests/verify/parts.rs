//! A project that has several parts.

use super::Terminal;
use regent_code::{Verifier, VerifyRunner};
use regent_tools::{DenyAll, ToolContext};
use std::sync::{Arc, Mutex};

/// `web/` beside `api/`, and nothing in the folder above them: each part is
/// checked in its own folder, and the first red one is the verdict.
#[tokio::test]
async fn a_project_of_several_parts_is_checked_part_by_part() {
    let dir = tempfile::tempdir().unwrap();
    for (file, text) in [
        ("README.md", ""),
        ("api/go.mod", ""),
        ("apps/web/package.json", r#"{"scripts":{"test":"x"}}"#),
        ("node_modules/x/package.json", r#"{"scripts":{"test":"x"}}"#),
    ] {
        let at = dir.path().join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    std::fs::rename(dir.path().join("apps/web"), dir.path().join("web")).unwrap();
    let checked = async |answer: fn(&str) -> (i32, &'static str)| {
        let terminal = Arc::new(Terminal {
            lines: Mutex::default(),
            answer,
            said: "3 passed",
            sandboxed: false,
        });
        let ctx = ToolContext::new(dir.path().to_owned(), Arc::new(DenyAll));
        let runner = VerifyRunner::new(terminal.clone(), ctx);
        let outcome = runner.verify(dir.path()).await.map_err(|e| e.to_string());
        let lines = terminal.lines.lock().unwrap().clone();
        (outcome.map(|o| o.map(|o| (o.passed, o.summary))), lines)
    };
    let (all, lines) = checked(|_| (0, "")).await;
    assert_eq!(lines, ["go test ./...", "npm test"]);
    assert_eq!(
        all.unwrap().unwrap(),
        (true, "api: 3 passed; web: 3 passed".into())
    );

    let (red, lines) = checked(|line| (i32::from(line == "go test ./..."), "")).await;
    assert!(!red.unwrap().unwrap().0);
    assert_eq!(lines, ["go test ./...", "go version"], "the verdict stands");

    // Go isn't here: that says nothing, and the other part is checked anyway.
    let (half, _) = checked(|line| (i32::from(line.starts_with("go ")), "")).await;
    let said = half.unwrap().unwrap().1;
    assert!(
        said.contains("api: could not be checked") && said.contains("web: 3"),
        "{said}"
    );
    let (none, _) = checked(|_| (1, "")).await;
    assert!(none.is_err(), "nothing was checked: {none:?}");
}
