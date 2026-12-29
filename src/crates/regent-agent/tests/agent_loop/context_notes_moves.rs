//! A context note must stay legal when the transcript changes under it:
//! after `/undo` or compaction it is placed again as the next request's
//! note, and it never lands between a tool call and its results.

use super::context_notes::{Recording, agent, store};
use crate::helpers::{
    call, constitution_room, echo_catalog, test_context, text_response, tool_call_response,
};
use regent_agent::{Agent, AgentConfig, CompressionConfig, ContextNotes};
use regent_kernel::{ChatMessage, Role};
use regent_providers::ChatProvider;
use serde_json::json;
use std::sync::Arc;

/// Every tool result follows its assistant's `tool_calls` (or a sibling
/// result) directly: what Anthropic and OpenAI both insist on.
fn assert_legal(request: &[ChatMessage]) {
    for (i, m) in request.iter().enumerate() {
        if m.role == Role::Tool {
            let prev = &request[i - 1];
            assert!(
                prev.role == Role::Tool || !prev.tool_calls.is_empty(),
                "tool result {i} is cut off from its call: {request:?}"
            );
        }
        if !m.tool_calls.is_empty() {
            let next = request.get(i + 1).map(|n| n.role);
            assert_eq!(next, Some(Role::Tool), "call {i} lost its results");
        }
    }
}

#[tokio::test]
async fn a_note_is_placed_again_after_undo_not_left_at_a_stale_index() {
    let (_dir, store) = store();
    let provider = Recording::new(vec![
        text_response("one"),
        text_response("two"),
        text_response("three"),
        tool_call_response(vec![call("a", "echo", json!({"text": "a"}))]),
        tool_call_response(vec![call("b", "echo", json!({"text": "b"}))]),
        text_response("done"),
    ]);
    let mut agent = agent(Arc::clone(&provider), &store);
    agent.run_turn("first").await.unwrap();
    agent.run_turn("second").await.unwrap();
    agent
        .context_notes()
        .push_once("k", ContextNotes::NEXT, "NOTE".into());
    agent.run_turn("third").await.unwrap();

    assert!(
        agent
            .rewind(regent_agent::Back::Turns(3))
            .unwrap()
            .is_some()
    );
    agent.run_turn("x").await.unwrap();

    for i in 3..6 {
        let request = provider.seen.lock().unwrap()[i].clone();
        assert_legal(&request);
        let words = provider.texts(i);
        assert_eq!(words[0], (Role::User, "NOTE".into()), "{words:?}");
        assert_eq!(words[1], (Role::User, "x".into()), "{words:?}");
        assert_eq!(words.iter().filter(|w| w.1 == "NOTE").count(), 1);
    }
}

#[tokio::test]
async fn a_note_is_placed_again_after_compaction() {
    let (_dir, store) = store();
    let big = "x".repeat(400);
    let provider = Recording::new(vec![
        text_response("answer one"),
        text_response("answer two"),
        text_response("SUMMARY OF EARLIER WORK"),
        text_response("final answer"),
    ]);
    let config = AgentConfig {
        max_context_tokens: 500 + constitution_room(),
        compression: CompressionConfig {
            protect_last_n: 2,
            ..Default::default()
        },
        ..AgentConfig::default()
    };
    let mut agent = Agent::new(
        provider.clone() as Arc<dyn ChatProvider>,
        echo_catalog(),
        Arc::clone(&store),
        test_context(),
        "system",
        config,
    )
    .unwrap();
    // Placed in turn 1, so its recorded index (0) is stale once history shrinks.
    agent
        .context_notes()
        .push_once("k", ContextNotes::NEXT, "NOTE".into());
    agent.run_turn(&big).await.unwrap();
    agent.run_turn(&big).await.unwrap();
    let before = agent.session_id().clone();
    agent.run_turn(&big).await.unwrap();
    assert_ne!(&before, agent.session_id(), "the session was compacted");

    // The summarizer's own call is request 2; the turn's call is request 3.
    let last = provider.texts(3);
    assert_eq!(last.last().unwrap().1, big, "the user's message is last");
    assert_eq!(
        last[last.len() - 2],
        (Role::User, "NOTE".into()),
        "{last:?}"
    );
}

#[tokio::test]
async fn a_note_recorded_inside_a_tool_run_waits_for_the_results() {
    let (_dir, store) = store();
    let provider = Recording::new(vec![
        tool_call_response(vec![
            call("a", "echo", json!({"text": "a"})),
            call("b", "echo", json!({"text": "b"})),
        ]),
        text_response("done"),
    ]);
    let mut agent = agent(Arc::clone(&provider), &store);
    // Index 2 is between the assistant's calls and their first result.
    *provider.after_first.lock().unwrap() = Some((agent.context_notes(), 2));

    agent.run_turn("go").await.unwrap();

    let second = provider.seen.lock().unwrap()[1].clone();
    assert_legal(&second);
    assert_eq!(second.len(), 5, "{second:?}");
    assert_eq!(second[4].content.as_deref(), Some("LATE NOTE"));
}
