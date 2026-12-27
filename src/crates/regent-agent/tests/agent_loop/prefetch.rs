//! A read code runs ahead of a turn (Regent anywhere reads the screen while
//! the key is held): it joins the transcript as the model's own tool call,
//! right after the user's message and before the first model call.

use crate::helpers::{ScriptedProvider, test_context, text_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolDefinition};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::Arc;

struct Clock;

#[async_trait]
impl ToolExecutor for Clock {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        if args["question"] == "slow" {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        Ok(json!({"time": "12:00"}).to_string())
    }
}

fn agent(store: &Arc<Store>, replies: Vec<&str>) -> Agent {
    agent_in(store, replies, test_context())
}

fn agent_in(store: &Arc<Store>, replies: Vec<&str>, ctx: ToolContext) -> Agent {
    let mut catalog = ToolCatalog::new();
    for name in ["current_time", "write_file", "read_file", "computer_use"] {
        let definition = ToolDefinition {
            name: name.into(),
            description: name.into(),
            parameters: json!({"type": "object"}),
            toolset: "test".into(),
        };
        catalog.register(definition, Arc::new(Clock)).unwrap();
    }
    let provider = ScriptedProvider::scripted(replies.into_iter().map(text_response).collect());
    let config = AgentConfig::default();
    Agent::new(
        provider,
        Arc::new(catalog),
        Arc::clone(store),
        ctx,
        "system",
        config,
    )
    .unwrap()
}

#[tokio::test]
async fn a_prefetched_read_is_already_answered_when_the_model_starts() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, vec!["It's noon."]);
    assert!(agent.prefetch("current_time", json!({})).await);
    assert_eq!(
        agent.run_turn("what time is it?").await.unwrap(),
        "It's noon."
    );

    let rows = store.get_conversation(agent.session_id()).unwrap();
    let roles: Vec<Role> = rows.iter().map(|r| r.message.role).collect();
    assert_eq!(
        roles,
        vec![Role::User, Role::Assistant, Role::Tool, Role::Assistant]
    );
    assert_eq!(rows[1].message.tool_calls[0].name, "current_time");
    assert!(
        rows[2]
            .message
            .content
            .as_deref()
            .unwrap()
            .contains("12:00")
    );
}

#[tokio::test]
async fn a_refused_prefetch_runs_nothing_and_adds_nothing() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, vec!["ok"]);
    assert!(
        !agent
            .prefetch("write_file", json!({"path": "a", "content": "b"}))
            .await
    );
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows.len(), 2, "just the question and the answer");
}

fn in_folder(dir: &std::path::Path) -> ToolContext {
    ToolContext::new(dir.to_path_buf(), Arc::new(regent_tools::DenyAll))
}

#[tokio::test]
async fn a_new_session_reads_the_folders_agents_md_once() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("AGENTS.md"), "run cargo test").unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent_in(&store, vec!["ok", "ok"], in_folder(dir.path()));
    assert!(agent.read_project_notes().await);
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows[1].message.tool_calls[0].name, "read_file");
    assert!(
        rows[1].message.tool_calls[0]
            .arguments
            .contains("AGENTS.md")
    );
    // Once the session has a turn, it is no longer new.
    assert!(!agent.read_project_notes().await);
}

#[tokio::test]
async fn no_agents_md_or_a_waiting_read_means_nothing_is_added() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut bare = agent_in(&store, vec!["ok"], in_folder(dir.path()));
    assert!(!bare.read_project_notes().await, "no AGENTS.md");

    std::fs::write(dir.path().join("AGENTS.md"), "notes").unwrap();
    let mut busy = agent_in(&store, vec!["ok"], in_folder(dir.path()));
    assert!(busy.prefetch("current_time", json!({})).await);
    assert!(
        !busy.read_project_notes().await,
        "the screen read keeps its slot"
    );
}

#[tokio::test]
async fn a_slow_screen_read_does_not_delay_a_greeting_or_leak_into_the_next_turn() {
    use std::time::{Duration, Instant};
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, vec!["Hi.", "All fine."]);
    let start = Instant::now();
    assert!(
        agent
            .prefetch(
                "computer_use",
                json!({"action":"screenshot", "question":"slow"})
            )
            .await
    );
    assert_eq!(
        agent
            .run_turn("Hello\n\n[Regent anywhere: Use the screen result if present.]")
            .await
            .unwrap(),
        "Hi."
    );
    let elapsed = start.elapsed();
    eprintln!("greeting with a five-second screen read: {elapsed:?}");
    assert!(elapsed < Duration::from_millis(1500), "{elapsed:?}");
    agent.run_turn("How are you?").await.unwrap();
    assert!(
        store
            .get_conversation(agent.session_id())
            .unwrap()
            .iter()
            .all(|row| row.message.role != Role::Tool)
    );
}

#[tokio::test]
async fn a_ready_screen_read_still_precedes_the_answer() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, vec!["A clock."]);
    assert!(
        agent
            .prefetch(
                "computer_use",
                json!({"action":"screenshot", "question":"fast"})
            )
            .await
    );
    agent.run_turn("What is this?").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows[1].message.tool_calls[0].name, "computer_use");
    assert_eq!(rows[2].message.role, Role::Tool);
    assert!(
        rows[2]
            .message
            .content
            .as_deref()
            .unwrap()
            .contains("12:00")
    );
}

#[tokio::test]
async fn a_screen_question_waits_for_an_authorized_look() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent(&store, vec!["A clock."]);
    assert!(
        agent
            .prefetch(
                "computer_use",
                json!({"action":"screenshot","question":"slow"})
            )
            .await
    );
    agent
        .run_turn("What do you see on my screen?")
        .await
        .unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert!(rows.iter().any(|row| row.message.role == Role::Tool));
}
