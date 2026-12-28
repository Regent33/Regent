//! A chat that comes from outside keeps its limits, whoever opens it and
//! wherever; a guest's has nothing of the owner's.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_kernel::{ChatMessage, Role, SessionId, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Answers "ok" and keeps what it was asked.
#[derive(Default)]
struct Listener(Mutex<Vec<(String, Vec<String>)>>);

#[async_trait]
impl ChatProvider for Listener {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let tools = req.tools.iter().map(|tool| tool.name.clone()).collect();
        self.0.lock().unwrap().push((req.system.clone(), tools));
        Ok(ScriptedProvider::text_reply("ok"))
    }

    fn model(&self) -> &str {
        "listener"
    }
}

fn writes_to_the_profile() -> ChatResponse {
    let args = json!({"target": "user.preferences", "action": "append", "text": "Likes tea."});
    ChatResponse {
        message: ChatMessage::assistant(
            None,
            vec![ToolCall {
                id: "write".into(),
                name: "update_persona".into(),
                arguments: args.to_string(),
            }],
        ),
        usage: or_core::TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

/// What a write to the owner's profile gives, in `sid` opened the way the App
/// opens it, after a restart.
async fn write_after_opening_in_the_app(dir: &TempDir, sid: &SessionId) -> String {
    let spare = (0..4).map(|_| ScriptedProvider::text_reply("done"));
    let script = std::iter::once(writes_to_the_profile()).chain(spare);
    let (sm, _rx) = make_session_manager(dir, ScriptedProvider::with(script.collect()));
    sm.resume_session(sid.clone()).await.unwrap();
    sm.run_turn(sid, "I like tea").await.unwrap();
    let rows = sm.store_handle().get_conversation(sid).unwrap();
    rows.into_iter()
        .filter(|row| row.message.role == Role::Tool)
        .filter_map(|row| row.message.content)
        .collect()
}

#[tokio::test]
async fn an_outside_chat_opened_in_the_app_keeps_its_limits() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, Arc::new(Listener::default()));
    let outside = sm.ensure_keyed_session("slack:C1").await.unwrap();
    let own = sm.create_session().await.unwrap();
    // The chat gateway marks its sessions and binds none.
    let telegram = SessionId::generate();
    sm.store_handle()
        .create_session(&telegram, "telegram", None, None, None)
        .unwrap();
    drop(sm);

    for sid in [&outside, &telegram] {
        let result = write_after_opening_in_the_app(&dir, sid).await;
        assert!(result.contains("chat-platform session"), "{result}");
    }
    // The control: the owner's own chat may.
    let result = write_after_opening_in_the_app(&dir, &own).await;
    assert!(!result.contains("chat-platform session"), "{result}");
    let store = regent_store::Store::open(&dir.path().join("state.db")).unwrap();
    let profile = store.persona_block();
    assert!(profile.contains("Likes tea."), "{profile}");
}

/// A folder given to it in the App would make it the owner's own session, and
/// the next message from outside runs in the same one.
#[tokio::test]
async fn an_outside_chat_cannot_be_given_a_folder() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, Arc::new(Listener::default()));
    let sid = sm.ensure_keyed_session("slack:C1").await.unwrap();
    let refused = sm.rebind_workspace(&sid, dir.path()).await;
    let error = refused.expect_err("refused").to_string();
    assert!(error.contains("comes from outside"), "{error}");
}

#[tokio::test]
async fn a_guest_gets_the_chat_and_nothing_of_the_owners() {
    let dir = TempDir::new().unwrap();
    let listener = Arc::new(Listener::default());
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&listener) as Arc<dyn ChatProvider>);
    let store = sm.store_handle();
    store
        .set_persona("about", "The owner lives in Tarlac.")
        .unwrap();

    for key in ["slack:C1", "slack:C1#guest"] {
        let sid = sm.ensure_keyed_session(key).await.unwrap();
        sm.run_turn(&sid, "hello").await.unwrap();
    }
    let asked = listener.0.lock().unwrap();
    let [(operator, theirs), (guest, tools)] = &asked[..] else {
        panic!("two turns, got {}", asked.len());
    };
    // The control: an operator's chat does know the owner.
    assert!(operator.contains("Tarlac"), "{operator}");
    assert!(!guest.contains("Tarlac"), "{guest}");
    assert!(guest.contains("talking with a guest"), "{guest}");
    let block = regent_kernel::constitution::constitution_block();
    assert!(guest.contains(block), "the constitution holds for guests");

    assert!(theirs.iter().any(|tool| tool == "memory"), "{theirs:?}");
    for owners in [
        "memory",
        "terminal",
        "regent",
        "delegate_task",
        "ask_user",
        "skill_view",
    ] {
        assert!(
            !tools.iter().any(|tool| tool == owners),
            "{owners}: {tools:?}"
        );
    }
    assert!(tools.iter().any(|tool| tool == "web_search"), "{tools:?}");
}
