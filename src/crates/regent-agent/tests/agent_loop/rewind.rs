//! `/undo` and `/retry`: the last turns go, from the store and from the
//! live transcript, and the session carries on from what's left.

use crate::helpers::{ScriptedProvider, test_context, text_response};
use regent_agent::{Agent, AgentConfig, Back};
use regent_store::Store;
use regent_tools::ToolCatalog;
use std::sync::Arc;

fn agent(store: &Arc<Store>, replies: &[&str]) -> Agent {
    let provider = ScriptedProvider::scripted(replies.iter().map(|r| text_response(r)).collect());
    Agent::new(
        provider,
        Arc::new(ToolCatalog::new()),
        Arc::clone(store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
}

fn texts(store: &Store, agent: &Agent) -> Vec<String> {
    let rows = store.get_conversation(agent.session_id()).unwrap();
    rows.into_iter()
        .map(|r| r.message.content.unwrap_or_default())
        .collect()
}

#[tokio::test]
async fn undoing_drops_the_last_turns_and_the_session_carries_on() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, &["re one", "re two", "re three", "re again"]);
    for text in ["one", "two", "three"] {
        agent.run_turn(text).await.unwrap();
    }

    assert_eq!(
        agent.rewind(Back::Turns(2)).unwrap().as_deref(),
        Some("two")
    );
    assert_eq!(texts(&store, &agent), ["one", "re one"]);

    // The live transcript was cut too: the next turn follows "re one".
    assert_eq!(agent.run_turn("again").await.unwrap(), "re again");
    assert_eq!(
        texts(&store, &agent),
        ["one", "re one", "again", "re again"]
    );
}

#[tokio::test]
async fn undoing_more_turns_than_there_are_changes_nothing() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, &["re one"]);
    agent.run_turn("one").await.unwrap();

    assert_eq!(agent.rewind(Back::Turns(3)).unwrap(), None);
    assert_eq!(texts(&store, &agent), ["one", "re one"]);
}

/// The App's Edit and Try again name the message itself: the same words may
/// have been sent twice.
#[tokio::test]
async fn going_back_to_a_message_drops_it_and_what_follows() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, &["re one", "re same", "re same again"]);
    for text in ["one", "same", "same"] {
        agent.run_turn(text).await.unwrap();
    }
    let rows = store.get_conversation(agent.session_id()).unwrap();

    // Not a message of the user's: nothing changes.
    assert_eq!(agent.rewind(Back::To(rows[1].id)).unwrap(), None);
    assert_eq!(agent.rewind(Back::To(-1)).unwrap(), None);
    assert_eq!(texts(&store, &agent).len(), 6);

    let went = agent.rewind(Back::To(rows[2].id)).unwrap();
    assert_eq!(went.as_deref(), Some("same"));
    assert_eq!(texts(&store, &agent), ["one", "re one"]);
}

/// Sent, but not among the rows the App knows (the chat was shortened since):
/// it is the engine's last message, or nothing goes.
#[tokio::test]
async fn the_newest_message_is_known_by_its_words() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, &["re one", "re goal"]);
    agent.run_turn("one").await.unwrap();
    let written_out = "Work toward this goal.\n\nThe goal: tidy up\n\nBefore you finish, check.";
    agent.run_turn(written_out).await.unwrap();

    let other = Back::Newest("one".into());
    assert_eq!(
        agent.rewind(other).unwrap(),
        None,
        "that one isn't the last"
    );
    assert_eq!(texts(&store, &agent).len(), 4);
    let went = agent.rewind(Back::Newest("tidy up".into())).unwrap();
    assert_eq!(went.as_deref(), Some(written_out));
    assert_eq!(texts(&store, &agent), ["one", "re one"]);
}

/// His word to himself, which ended a turn, is no message of the user's.
#[test]
fn both_ways_a_turn_is_ended_are_his_own_words() {
    assert!(regent_agent::ends_a_turn(regent_agent::WRAP_UP_PROMPT));
    assert!(regent_agent::ends_a_turn(regent_agent::STUCK_PROMPT));
    assert!(!regent_agent::ends_a_turn("stop calling tools"));
}
