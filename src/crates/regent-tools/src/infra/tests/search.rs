//! `search_files` in a folder. Split from `search.rs` (file-size rule).

use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

#[tokio::test]
async fn finds_matches_and_skips_excluded_dirs() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.rs"), "fn alpha() {}\nfn beta() {}").unwrap();
    std::fs::create_dir_all(dir.path().join("node_modules")).unwrap();
    std::fs::write(dir.path().join("node_modules/b.rs"), "fn alpha_hidden() {}").unwrap();

    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let out = SearchFilesTool
        .execute(json!({"pattern": "fn alpha"}), &ctx)
        .await
        .unwrap();
    let value: Value = serde_json::from_str(&out).unwrap();
    let matches = value["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 1, "node_modules must be skipped");
    assert_eq!(matches[0]["line_number"], 1);
    assert_eq!(matches[0]["file"], "a.rs", "as read_file takes it");
}

#[tokio::test]
async fn invalid_regex_is_error_json() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let out = SearchFilesTool
        .execute(json!({"pattern": "("}), &ctx)
        .await
        .unwrap();
    assert!(out.contains("invalid regex"));
}
