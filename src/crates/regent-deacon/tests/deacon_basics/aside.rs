//! `session.aside` (the CLI's `/btw`): answers while the session's turn is
//! still running, sends the model no tools, and leaves nothing behind.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::sync::Notify;

/// The turn's model call waits for `release`; any later call (the aside)
/// answers at once.
#[derive(Default)]
struct HeldTurn {
    calls: AtomicUsize,
    entered: Notify,
    release: Notify,
    requests: Mutex<Vec<ChatRequest>>,
}

#[async_trait]
impl ChatProvider for HeldTurn {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        self.requests.lock().unwrap().push(req.clone());
        if call == 0 {
            self.entered.notify_one();
            self.release.notified().await;
            return Ok(ScriptedProvider::text_reply("the turn's answer"));
        }
        Ok(ScriptedProvider::text_reply(
            "<think>hmm</think> You asked about the deck.",
        ))
    }

    fn model(&self) -> &str {
        "held"
    }
}

#[tokio::test]
async fn an_aside_answers_mid_turn_without_tools_and_saves_nothing() {
    let dir = TempDir::new().unwrap();
    let provider = Arc::new(HeldTurn::default());
    let (sm, _rx) = make_session_manager(&dir, provider.clone());
    let sid = sm.create_session().await.unwrap();

    let (turn_sm, turn_sid) = (Arc::clone(&sm), sid.clone());
    let turn = tokio::spawn(async move { turn_sm.run_turn(&turn_sid, "make a deck").await });
    provider.entered.notified().await;

    // The turn holds its agent; the aside still answers.
    let answer = sm.aside(&sid, "what did I ask for?").await.unwrap();
    assert_eq!(answer, "You asked about the deck.");
    let aside = provider.requests.lock().unwrap()[1].clone();
    assert!(aside.tools.is_empty(), "an aside can't act");
    let values = regent_kernel::constitution::constitution_block();
    assert!(aside.system.contains(values), "ADR-028 holds here too");
    let asked = aside.messages[0].content.clone().unwrap();
    assert!(asked.contains("User: make a deck"), "{asked}");
    assert!(
        asked.ends_with("Side question: what did I ask for?"),
        "{asked}"
    );

    provider.release.notify_one();
    assert_eq!(turn.await.unwrap().unwrap(), "the turn's answer");
    let saved = sm.store_handle().get_conversation(&sid).unwrap();
    let texts: Vec<_> = saved
        .iter()
        .filter_map(|r| r.message.content.clone())
        .collect();
    assert_eq!(
        texts,
        ["make a deck", "the turn's answer"],
        "the aside left no trace"
    );
}

#[tokio::test]
async fn an_aside_on_an_unknown_session_is_refused() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, Arc::new(HeldTurn::default()));
    let missing = regent_kernel::SessionId::from_string("sess_missing".to_owned());
    let err = sm.aside(&missing, "anything").await.unwrap_err();
    assert!(err.to_string().contains("session not found"), "{err}");
}
