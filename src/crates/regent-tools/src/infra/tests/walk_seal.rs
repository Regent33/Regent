//! Critic C1: the folder walkers (`search_files`, `glob`, `ls`) skip every
//! entry `ToolContext::resolve` would refuse. A walk from a folder that holds
//! a Regent home never reaches its keys, and a chat-platform session never
//! reaches the owner's artifacts; skipped entries leave no trace.

use super::SearchFilesTool;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::{CHAT_ARTIFACTS, ToolContext};
use crate::infra::glob::GlobTool;
use crate::infra::ls::LsTool;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const CANARY: &str = "sk-walk-canary";

/// A user folder holding `.regent` with its keys, its log, one attachment,
/// one owner artifact and one file in the chat area, each with the canary.
fn layout(user: &Path) -> PathBuf {
    let regent = user.join(".regent");
    let artifacts = regent.join("artifacts");
    std::fs::create_dir_all(artifacts.join("report")).unwrap();
    std::fs::create_dir_all(artifacts.join(CHAT_ARTIFACTS)).unwrap();
    std::fs::create_dir_all(regent.join("logs")).unwrap();
    std::fs::create_dir_all(regent.join("attachments")).unwrap();
    std::fs::write(regent.join(".env"), format!("OPENROUTER_API_KEY={CANARY}")).unwrap();
    std::fs::write(regent.join("logs/regent.log"), format!("log {CANARY}")).unwrap();
    std::fs::write(regent.join("attachments/x.txt"), format!("att {CANARY}")).unwrap();
    std::fs::write(artifacts.join("report/notes.md"), format!("owner {CANARY}")).unwrap();
    let mine = artifacts.join(CHAT_ARTIFACTS).join("mine.md");
    std::fs::write(mine, format!("chat {CANARY}")).unwrap();
    regent
}

fn stranger(cwd: &Path, regent: &Path) -> ToolContext {
    ToolContext::new_sandboxed(cwd.to_path_buf(), cwd.to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(regent.to_path_buf())
        .with_artifacts_dir(regent.join("artifacts").join(CHAT_ARTIFACTS))
        .untrusted()
}

fn owner(cwd: &Path, regent: &Path) -> ToolContext {
    ToolContext::new_sandboxed(cwd.to_path_buf(), cwd.to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(regent.to_path_buf())
        .with_artifacts_dir(regent.join("artifacts"))
}

async fn call(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> String {
    tool.execute(args, ctx).await.unwrap()
}

fn found(out: &str, key: &str) -> Vec<String> {
    let value: Value = serde_json::from_str(out).unwrap();
    let items = value[key].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| {
            item.get("file")
                .unwrap_or(item)
                .as_str()
                .unwrap()
                .replace('\\', "/")
        })
        .collect()
}

#[tokio::test]
async fn an_untrusted_search_finds_neither_the_keys_nor_the_owners_work() {
    let user = tempfile::tempdir().unwrap();
    let regent = layout(user.path());
    let ctx = stranger(user.path(), &regent);
    let out = call(&SearchFilesTool, json!({"pattern": CANARY}), &ctx).await;
    let files = found(&out, "matches");
    assert_eq!(files.len(), 1, "only the chat area's own file: {out}");
    assert!(files[0].ends_with("chat/mine.md"), "{out}");
    for text in ["OPENROUTER_API_KEY", "owner ", "log ", "att "] {
        assert!(!out.contains(text), "{out}");
    }
}

#[tokio::test]
async fn an_untrusted_glob_and_ls_list_neither() {
    let user = tempfile::tempdir().unwrap();
    let regent = layout(user.path());
    let ctx = stranger(user.path(), &regent);
    let out = call(&GlobTool, json!({"pattern": "**/*"}), &ctx).await;
    let files = found(&out, "files");
    assert!(files.iter().all(|f| f.ends_with("chat/mine.md")), "{out}");
    for name in [".env", "report", "regent.log", "x.txt"] {
        assert!(!out.contains(name), "{out}");
    }
    // `.regent` is the owner's: a listing above it does not even name it.
    let out = call(&LsTool, json!({}), &ctx).await;
    assert!(!out.contains(".regent"), "{out}");
}

/// The App starts the deacon in `$REGENT_HOME/artifacts`: a chat session's
/// default folder there is the owner's, so a walk from it is refused whole.
#[tokio::test]
async fn an_untrusted_walk_from_the_owners_artifacts_is_refused() {
    let user = tempfile::tempdir().unwrap();
    let regent = layout(user.path());
    let ctx = stranger(&regent.join("artifacts"), &regent);
    let search = call(&SearchFilesTool, json!({"pattern": CANARY}), &ctx).await;
    let glob = call(&GlobTool, json!({"pattern": "**/*"}), &ctx).await;
    let ls = call(&LsTool, json!({}), &ctx).await;
    for out in [search, glob, ls] {
        assert!(out.contains("error"), "{out}");
        assert!(!out.contains("report") && !out.contains("owner "), "{out}");
    }
}

/// The owner's own session keeps its artifacts, log and attachments.
#[tokio::test]
async fn an_owner_walk_finds_the_owners_artifacts_but_never_the_keys() {
    let user = tempfile::tempdir().unwrap();
    let regent = layout(user.path());
    let ctx = owner(user.path(), &regent);
    let out = call(&SearchFilesTool, json!({"pattern": CANARY}), &ctx).await;
    let files = found(&out, "matches");
    assert_eq!(files.len(), 4, "{out}");
    for name in ["report/notes.md", "logs/regent.log", "attachments/x.txt"] {
        assert!(files.iter().any(|f| f.ends_with(name)), "{out}");
    }
    assert!(!out.contains("OPENROUTER_API_KEY"), "{out}");
    let out = call(&GlobTool, json!({"pattern": "**/*"}), &ctx).await;
    assert!(out.contains("notes.md") && !out.contains(".env"), "{out}");
}

/// One that is named isn't walked to, so the walk's filter doesn't see it.
#[tokio::test]
async fn a_strangers_search_in_the_owners_report_by_name_is_refused() {
    let user = tempfile::tempdir().unwrap();
    let regent = layout(user.path());
    let args = json!({"pattern": "owner", "path": ".regent/artifacts/report/notes.md"});
    let out = call(
        &SearchFilesTool,
        args.clone(),
        &stranger(user.path(), &regent),
    )
    .await;
    assert!(out.contains("error") && !out.contains(CANARY), "{out}");
    let out = call(&SearchFilesTool, args, &owner(user.path(), &regent)).await;
    assert!(out.contains(CANARY), "the owner finds it: {out}");
}
