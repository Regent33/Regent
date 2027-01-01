//! "Compact" on demand, and a shortened chat that is still one whole chat.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::{Dispatcher, RpcRequest, SessionManager};
use regent_kernel::SessionId;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

/// Says a lot, and little when it is asked to sum up.
struct Talker;

#[async_trait]
impl ChatProvider for Talker {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let asked = format!("{:?}", req.system);
        let short = asked.contains("You compress agent conversation history");
        if asked.contains("quick side question") {
            let seen = req.messages[0].content.as_deref().unwrap_or_default();
            let saw = seen.contains("User: and the newest?");
            return Ok(ScriptedProvider::text_reply(match saw {
                true => "saw the newest",
                false => "saw an old half",
            }));
        }
        let said = format!("answer {}", "word ".repeat(300));
        Ok(ScriptedProvider::text_reply(match short {
            true => "they counted to twenty",
            false => &said,
        }))
    }
    fn model(&self) -> &str {
        "talker"
    }
}

async fn ask(sm: &Arc<SessionManager>, method: &str, id: &str) -> Value {
    let (tx, mut heard) = unbounded_channel();
    let request = RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params: json!({"session_id": id}),
        id: Some(json!(1)),
    };
    Dispatcher::new(Arc::clone(sm), tx).handle(request).await;
    serde_json::from_str(&heard.recv().await.unwrap()).unwrap()
}

#[tokio::test]
async fn a_chat_is_shortened_when_asked_and_shown_whole_afterwards() {
    let dir = TempDir::new().unwrap();
    let (sm, mut events) = make_session_manager(&dir, Arc::new(Talker));
    let chat = sm.create_session().await.unwrap();

    let nothing = ask(&sm, "session.compact", chat.as_str()).await;
    assert_eq!(nothing["result"]["compacted"], false, "{nothing}");
    for n in 0..20 {
        sm.run_turn(&chat, &format!("question {n}")).await.unwrap();
    }
    sm.rename_session(&chat, "Counting").unwrap();
    let before = ask(&sm, "context.budget", chat.as_str()).await;
    while events.try_recv().is_ok() {}

    let done = ask(&sm, "session.compact", chat.as_str()).await;
    assert_eq!(done["result"]["compacted"], true, "{done}");
    assert_eq!(done["result"]["before"], before["result"]["used"]);
    let after = ask(&sm, "context.budget", chat.as_str()).await;
    assert_eq!(done["result"]["after"], after["result"]["used"]);
    assert!(
        after["result"]["used"].as_u64() < before["result"]["used"].as_u64(),
        "{done}"
    );
    // The bar at the bottom hears of it at once.
    let told: Value = serde_json::from_str(&events.recv().await.unwrap()).unwrap();
    assert_eq!(told["method"], "turn.usage");
    assert_eq!(told["params"]["context_tokens"], done["result"]["after"]);
    assert_eq!(told["params"]["goes_on_as"], done["result"]["session_id"]);

    // Opened again by its old number or its new one, it is the same one chat.
    sm.run_turn(&chat, "and now?").await.unwrap();
    let newest = SessionId::from_string(done["result"]["session_id"].as_str().unwrap());
    assert_eq!(sm.resume_session(newest.clone()).await.unwrap(), newest);
    assert_eq!(sm.resume_session(chat.clone()).await.unwrap(), newest);
    assert!(sm.run_turn(&chat, "twice?").await.is_err(), "let go of");
    sm.run_turn(&newest, "and then?").await.unwrap();
    let store = regent_store::Store::open(&dir.path().join("state.db")).unwrap();
    let listed = store.list_chats(50).unwrap();
    let names: Vec<_> = listed.iter().map(|s| s.title.as_deref()).collect();
    assert_eq!(names, [Some("Counting")], "listed once, by its name");
    assert_eq!(done["result"]["session_id"], listed[0].id);
    let rows = sm.whole_chat(&newest).unwrap();
    assert_eq!(sm.whole_chat(&chat).unwrap().len(), rows.len());
    let texts: Vec<_> = rows
        .iter()
        .filter_map(|m| m.message.content.as_deref())
        .collect();
    for n in 0..20 {
        let question = format!("question {n}");
        assert_eq!(
            texts.iter().filter(|text| **text == question).count(),
            1,
            "{question}"
        );
    }
    assert_eq!(texts[texts.len() - 2], "and then?");
    assert!(
        !texts
            .iter()
            .any(|text| text.starts_with("[CONTEXT SUMMARY"))
    );
    assert!(
        rows.windows(2).all(|two| two[0].id < two[1].id),
        "in the order they came"
    );
}

/// `/btw`, the check of a goal and of a job read the stored chat. Once it was
/// shortened they read the half that had ended, and never saw the work since.
#[tokio::test]
async fn a_side_question_sees_what_was_said_after_it_was_shortened() {
    let dir = TempDir::new().unwrap();
    let (sm, _events) = make_session_manager(&dir, Arc::new(Talker));
    let chat = sm.create_session().await.unwrap();
    for n in 0..20 {
        sm.run_turn(&chat, &format!("question {n}")).await.unwrap();
    }
    let done = ask(&sm, "session.compact", chat.as_str()).await;
    assert_eq!(done["result"]["compacted"], true, "{done}");
    sm.run_turn(&chat, "and the newest?").await.unwrap();
    let said = sm.aside(&chat, "what came last?").await.unwrap();
    assert_eq!(said, "saw the newest");
}
