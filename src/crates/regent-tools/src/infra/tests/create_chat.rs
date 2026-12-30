//! A chat-platform session's Create projects live in its own area,
//! `artifacts/chat/create`, never in the owner's `artifacts/create`
//! (critic I1): it can neither overwrite nor export an owner project.

use super::export_tool::ExportProjectTool;
use super::project_tool::CreateProjectTool;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::{CHAT_ARTIFACTS, ToolContext};
use regent_media::application::project::write;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MOTION: &str = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":3}"#;
const OWNER_PAGE: &str = "<h1>the owner's pricing page</h1>";

/// The owner's project `pricing-page`, and a chat session built the way both
/// composition roots build one.
fn setup(home: &Path) -> (PathBuf, ToolContext) {
    let owner = home.join("artifacts").join("create");
    write(
        &owner,
        Some("pricing-page"),
        "Pricing",
        OWNER_PAGE,
        MOTION,
        &[],
    )
    .unwrap();
    let area = home.join("artifacts").join(CHAT_ARTIFACTS);
    std::fs::create_dir_all(&area).unwrap();
    let ctx = ToolContext::new_sandboxed(home.to_path_buf(), home.to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(home.to_path_buf())
        .with_artifacts_dir(area)
        .untrusted();
    (owner.join("pricing-page"), ctx)
}

async fn call(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> Value {
    let text = tool.execute(args, ctx).await.unwrap();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_create_by_an_owner_slug_makes_its_own_project() {
    let home = tempfile::tempdir().unwrap();
    let (owner, ctx) = setup(home.path());
    let args = json!({
        "slug": "pricing-page", "title": "Pricing", "kind": "motion",
        "html": "<h1>a stranger's page</h1>",
        "composition": {"width": 320, "height": 180, "fps": 10, "duration_s": 3},
    });
    let v = call(&CreateProjectTool, args, &ctx).await;
    assert_eq!(v["slug"], "pricing-page", "{v}");
    let dir = PathBuf::from(v["dir"].as_str().unwrap());
    let chat_store = home.path().join("artifacts/chat/create");
    assert!(dir.starts_with(&chat_store), "{dir:?}");
    let owners = std::fs::read_to_string(owner.join("index.html")).unwrap();
    assert_eq!(owners, OWNER_PAGE, "the owner's page is untouched");
    assert!(!owner.join("versions").exists(), "and gained no version");
}

#[tokio::test]
async fn a_chat_export_of_an_owner_project_finds_nothing() {
    let home = tempfile::tempdir().unwrap();
    let (owner, ctx) = setup(home.path());
    let ask = json!({"slug": "pricing-page", "format": "html"});
    let v = call(&ExportProjectTool, ask, &ctx).await;
    let error = v["error"].as_str().unwrap_or_default();
    assert!(error.contains("no project 'pricing-page'"), "{v}");
    assert!(!owner.join("exports").exists());
}
