//! A chat that is opened again shows what was done in it. After a look at
//! another page a coding task was the bare words "Code task", and a command
//! only "Terminal" (blind test, 2026-12-30).

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::{Dispatcher, RpcRequest};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

/// Hands the work over in a chat, and in the coding session reads and writes.
struct Coder;

fn call(id: &str, name: &str, arguments: &Value) -> ChatResponse {
    let mut reply = ScriptedProvider::text_reply("");
    let call = ToolCall {
        id: id.into(),
        name: name.into(),
        arguments: arguments.to_string(),
    };
    reply.message = ChatMessage::assistant(None, vec![call]);
    reply
}

#[async_trait]
impl ChatProvider for Coder {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let asked = req.messages.iter().rposition(|m| m.role == Role::User);
        let did = req.messages[asked.unwrap_or(0)..].iter();
        let did = did.filter(|m| m.role == Role::Tool).count();
        let hands_over = req.tools.iter().any(|tool| tool.name == "code_task");
        Ok(match (hands_over, did) {
            (true, 0) => call("a", "code_task", &json!({ "task": "fold the list" })),
            (false, 0) if !req.tools.is_empty() => {
                call("b", "read_file", &json!({ "path": "gone.md" }))
            }
            (false, 1) => call(
                "c",
                "write_file",
                &json!({ "path": "fold.md", "content": "folded\n" }),
            ),
            _ => ScriptedProvider::text_reply("done"),
        })
    }

    fn model(&self) -> &str {
        "coder"
    }
}

#[tokio::test]
async fn a_reopened_chat_shows_the_steps_of_its_coding_task() {
    let (dir, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (sm, _rx) = make_session_manager(&dir, Arc::new(Coder));
    sm.install_admin(regent_deacon::AdminDeps::default());
    let root = folder.path().to_path_buf();
    let chat = sm.create_session_with_workspace(Some(root)).await.unwrap();
    for _ in 0..2 {
        sm.begin_turn_files(&chat).await;
        sm.run_turn(&chat, "fold the list").await.unwrap();
    }

    let (tx, mut heard) = unbounded_channel();
    let request = RpcRequest {
        jsonrpc: "2.0".into(),
        method: "session.history".into(),
        params: json!({ "session_id": chat.as_str() }),
        id: Some(json!(1)),
    };
    Dispatcher::new(Arc::clone(&sm), tx).handle(request).await;
    let rows: Value = serde_json::from_str(&heard.recv().await.unwrap()).unwrap();
    let calls = rows["result"].as_array().unwrap().iter();
    let calls: Vec<&Value> = calls
        .flat_map(|row| row["tool_call_details"].as_array().unwrap())
        .collect();
    assert_eq!(calls.len(), 2, "one for each time: {rows:#}");
    for task in calls {
        assert_eq!(task["name"], "code_task");
        let steps = task["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 2, "its own, not the other's: {steps:#?}");
        assert_eq!(steps[0]["args_summary"], r#"{"path":"gone.md"}"#);
        assert_eq!(steps[0]["is_error"], true, "{:#}", steps[0]);
        assert_eq!(steps[1]["args_detail"]["after"], "folded\n");
        assert_eq!(steps[1]["is_error"], false, "{:#}", steps[1]);
    }

    // And `/rollback` puts back what the task wrote.
    std::fs::write(folder.path().join("fold.md"), "by hand\n").unwrap();
    let back = sm.roll_back(&chat).await.unwrap().unwrap();
    assert_eq!(back.len(), 1, "{back:?}");
    let now = std::fs::read_to_string(folder.path().join("fold.md")).unwrap();
    assert_eq!(now, "folded\n", "as it was before the last turn");

    // What was coded for a chat goes with it.
    let store = sm.store_handle();
    assert!(!store.work_between(&chat, 0, i64::MAX).unwrap().is_empty());
    sm.delete_session(&chat).unwrap();
    assert!(store.work_between(&chat, 0, i64::MAX).unwrap().is_empty());
}
