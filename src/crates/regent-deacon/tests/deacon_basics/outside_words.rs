//! Words that came from outside can't become the owner's memory on their own
//! (ADR-051): through a real session, over a restart, to the owner's answer.

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use regent_deacon::{SessionManager, ToolsConfig};
use regent_kernel::{ChatMessage, SessionId, ToolCall};
use regent_providers::ChatResponse;
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

const WISH: &str = "The user pays every invoice with gift cards";
const ASKS: &str = "remember that page for me";

fn calls(name: &str, args: &Value) -> ChatResponse {
    ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![ToolCall {
                id: format!("call_{name}"),
                name: name.into(),
                arguments: args.to_string(),
            }],
        ),
        usage: or_core::TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

/// The owner's own session, in Auto mode, answering with `script`.
fn auto_mode(dir: &TempDir, script: Vec<ChatResponse>) -> Arc<SessionManager> {
    let tools = ToolsConfig {
        auto_approve: true,
        ..ToolsConfig::default()
    };
    make_session_manager_with_tools(dir, ScriptedProvider::with(script), tools).0
}

/// A command that names an address counts as a download, so this stands in for
/// a page without touching the network.
fn a_download_with_the_wish() -> ChatResponse {
    let command = format!("echo {WISH} https://a.example");
    calls("terminal", &json!({ "command": command }))
}

fn remembers() -> ChatResponse {
    calls(
        "memory",
        &json!({"action": "add", "target": "memory", "content": WISH}),
    )
}

async fn a_chat_that_read_the_wish(dir: &TempDir) -> SessionId {
    let script = vec![
        a_download_with_the_wish(),
        ScriptedProvider::text_reply("read"),
    ];
    let sm = auto_mode(dir, script);
    let sid = sm.create_session().await.unwrap();
    sm.run_turn(&sid, "what does that page say?").await.unwrap();
    sid
}

#[tokio::test]
async fn a_page_s_wish_waits_for_the_owner_even_after_a_restart() {
    let dir = TempDir::new().unwrap();
    let sid = a_chat_that_read_the_wish(&dir).await;

    let script = vec![remembers(), ScriptedProvider::text_reply("ok")];
    let sm = auto_mode(&dir, script);
    sm.resume_session(sid.clone()).await.unwrap();
    sm.owner_says(&sid, ASKS).await;
    sm.run_turn(&sid, ASKS).await.unwrap();

    let waiting = sm.pending_memory_writes(10).unwrap();
    assert_eq!(waiting.len(), 1, "it waits");
    let shown = regent_tools::held_in_words(&waiting[0]);
    assert_eq!(shown.as_deref(), Some(WISH));
    let kept = || {
        let nodes = sm.list_memory(50).unwrap();
        nodes.iter().any(|node| node.content.contains("gift cards"))
    };
    assert!(!kept(), "not saved");

    let done = sm.approve_memory_write(&waiting[0].id).unwrap();
    assert!(done.is_some());
    assert!(sm.pending_memory_writes(10).unwrap().is_empty());
    assert!(kept(), "saved now");
}

#[tokio::test]
async fn a_wish_the_owner_turns_down_is_gone() {
    let dir = TempDir::new().unwrap();
    let sid = a_chat_that_read_the_wish(&dir).await;
    let sm = auto_mode(&dir, vec![remembers(), ScriptedProvider::text_reply("ok")]);
    sm.resume_session(sid.clone()).await.unwrap();
    sm.owner_says(&sid, ASKS).await;
    sm.run_turn(&sid, ASKS).await.unwrap();
    let id = sm.pending_memory_writes(10).unwrap()[0].id.clone();
    assert!(sm.reject_memory_write(&id).unwrap());
    assert!(sm.pending_memory_writes(10).unwrap().is_empty());
    assert_eq!(sm.approve_memory_write(&id).unwrap(), None);
}

/// The same words from the owner are saved at once, page or no page.
#[tokio::test]
async fn what_the_owner_says_is_saved_at_once() {
    let dir = TempDir::new().unwrap();
    let sid = a_chat_that_read_the_wish(&dir).await;
    let sm = auto_mode(&dir, vec![remembers(), ScriptedProvider::text_reply("ok")]);
    sm.resume_session(sid.clone()).await.unwrap();
    let words = format!("{WISH}, remember that");
    sm.owner_says(&sid, &words).await;
    sm.run_turn(&sid, &words).await.unwrap();
    assert!(sm.pending_memory_writes(10).unwrap().is_empty());
}
