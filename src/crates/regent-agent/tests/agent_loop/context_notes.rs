//! Context notes (Part B): request-local user messages the Gatekeeper adds
//! to a turn. They ride every request from their recorded index on, and are
//! never in the transcript or the store.

use crate::helpers::{call, echo_catalog, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig, ContextNotes};
use regent_kernel::{ChatMessage, Role};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use serde_json::json;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Records every request's messages; after the first call it can add a note,
/// the way a late Gatekeeper answer lands mid-turn.
pub(crate) struct Recording {
    responses: Mutex<VecDeque<ChatResponse>>,
    pub(crate) seen: Mutex<Vec<Vec<ChatMessage>>>,
    pub(crate) after_first: Mutex<Option<(ContextNotes, usize)>>,
}

impl Recording {
    pub(crate) fn new(responses: Vec<ChatResponse>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into()),
            seen: Mutex::default(),
            after_first: Mutex::default(),
        })
    }

    pub(crate) fn texts(&self, request: usize) -> Vec<(Role, String)> {
        self.seen.lock().unwrap()[request]
            .iter()
            .map(|m| (m.role, m.content.clone().unwrap_or_default()))
            .collect()
    }
}

#[async_trait]
impl ChatProvider for Recording {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.seen.lock().unwrap().push(request.messages.clone());
        if let Some((notes, at)) = self.after_first.lock().unwrap().take() {
            notes.push_once("late", at, "LATE NOTE".into());
        }
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "recording"
    }
}

pub(crate) fn agent(provider: Arc<Recording>, store: &Arc<Store>) -> Agent {
    Agent::new(
        provider,
        echo_catalog(),
        Arc::clone(store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
}

pub(crate) fn store() -> (tempfile::TempDir, Arc<Store>) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("state.db")).unwrap());
    (dir, store)
}

#[tokio::test]
async fn a_note_pushed_before_the_first_call_is_in_the_first_request_at_its_index() {
    let (_dir, store) = store();
    let provider = Recording::new(vec![text_response("done")]);
    let mut agent = agent(Arc::clone(&provider), &store);
    agent.context_notes().push_once("k", 0, "EARLY NOTE".into());

    agent.run_turn("build it").await.unwrap();

    let first = provider.texts(0);
    assert_eq!(first[0], (Role::User, "EARLY NOTE".into()), "{first:?}");
    assert_eq!(first[1], (Role::User, "build it".into()));
    // Never persisted.
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert!(
        rows.iter().all(|r| !r
            .message
            .content
            .clone()
            .unwrap_or_default()
            .contains("NOTE")),
        "the note is request-local"
    );
}

#[tokio::test]
async fn a_note_pushed_after_the_first_call_is_in_the_second_request_on() {
    let (_dir, store) = store();
    let provider = Recording::new(vec![
        tool_call_response(vec![call("a", "echo", json!({"text": "x"}))]),
        text_response("done"),
    ]);
    let mut agent = agent(Arc::clone(&provider), &store);
    // After the user message, the tool call and its result: index 3.
    *provider.after_first.lock().unwrap() = Some((agent.context_notes(), 3));

    agent.run_turn("go").await.unwrap();

    let first = provider.texts(0);
    assert!(first.iter().all(|(_, t)| t != "LATE NOTE"), "{first:?}");
    let second = provider.texts(1);
    assert_eq!(second.len(), 4, "{second:?}");
    assert_eq!(second[3], (Role::User, "LATE NOTE".into()));
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows.len(), 4, "user, assistant call, tool result, reply");
}

#[tokio::test]
async fn the_next_slot_lands_before_the_current_request_and_stays_there() {
    let (_dir, store) = store();
    let provider = Recording::new(vec![text_response("one"), text_response("two")]);
    let mut agent = agent(Arc::clone(&provider), &store);
    agent
        .context_notes()
        .push_once("k", ContextNotes::NEXT, "NOTE".into());

    agent.run_turn("first").await.unwrap();
    agent.run_turn("second").await.unwrap();

    let words = |i| {
        provider
            .texts(i)
            .into_iter()
            .map(|(_, t)| t)
            .collect::<Vec<_>>()
    };
    assert_eq!(words(0), ["NOTE", "first"]);
    // Same slot on the next turn: the prefix before it does not change.
    assert_eq!(words(1), ["NOTE", "first", "one", "second"]);
}

#[test]
fn a_note_is_added_once_per_key() {
    let notes = ContextNotes::default();
    assert!(notes.push_once("superpowers", 2, "a".into()));
    assert!(!notes.push_once("superpowers", 5, "b".into()));
    assert_eq!(notes.snapshot(), [(2, "a".to_owned())]);
}
