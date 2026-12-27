//! Several screen actions in one answer: done in order, and the rest of the
//! list is dropped as soon as one of them does not work out.

use crate::helpers::{ScriptedProvider, call, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolCall, ToolDefinition};
use regent_store::Store;
use regent_tools::{AllowAll, ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// Writes down what ran and whether it was told another screen action follows.
/// Fails when told to.
struct Hand(Arc<Mutex<Vec<String>>>);

#[async_trait]
impl ToolExecutor for Hand {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let more = ctx.steps().is_some_and(|steps| steps.more_follow());
        let mark = if more { "+" } else { "" };
        self.0
            .lock()
            .unwrap()
            .push(format!("{}{mark}", args["id"].as_str().unwrap()));
        Ok(match args["fail"].as_str() {
            Some(key) => json!({ key: "could not go on" }),
            None => json!({"ok": true, "done": args["worked"] == true}),
        }
        .to_string())
    }
}

/// Runs one answer made of `calls`; what ran, and what the model was told.
async fn answer(calls: Vec<ToolCall>) -> (Vec<String>, Vec<String>) {
    let (ran, told, _) = turn(calls).await;
    (ran, told)
}

/// The same, and what the user was told. "Done." is a second model call's.
async fn turn(calls: Vec<ToolCall>) -> (Vec<String>, Vec<String>, String) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("state.db")).unwrap());
    let ran = Arc::new(Mutex::default());
    let mut catalog = ToolCatalog::new();
    for name in ["computer_use", "control_app", "write_file"] {
        let definition = ToolDefinition {
            name: name.into(),
            description: name.into(),
            parameters: json!({"type": "object"}),
            toolset: "test".into(),
        };
        let hand = Arc::new(Hand(Arc::clone(&ran)));
        catalog.register(definition, hand).unwrap();
    }
    let mut agent = Agent::new(
        ScriptedProvider::scripted(vec![tool_call_response(calls), text_response("Done.")]),
        Arc::new(catalog),
        Arc::clone(&store),
        ToolContext::new(std::env::temp_dir(), Arc::new(AllowAll)),
        "system",
        AgentConfig::default(),
    )
    .unwrap();
    let reply = agent.run_turn("fill in the form").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let told = rows
        .into_iter()
        .filter(|row| row.message.role == Role::Tool)
        .filter_map(|row| row.message.content)
        .collect();
    let ran = ran.lock().unwrap().clone();
    (ran, told, reply)
}

fn step(id: &str, action: &str) -> ToolCall {
    call(id, "computer_use", json!({"id": id, "action": action}))
}

fn step_with(id: &str, tool: &str) -> ToolCall {
    call(id, tool, json!({"id": id}))
}

fn failing(id: &str, tool: &str) -> ToolCall {
    let args = json!({"id": id, "action": "click", "fail": "error"});
    call(id, tool, args)
}

#[tokio::test]
async fn the_rest_of_the_list_is_dropped_when_a_screen_action_fails() {
    let (ran, told) = answer(vec![
        step("name", "click"),
        failing("email", "computer_use"),
        step("text", "type"),
        call("save", "write_file", json!({"id": "save"})),
        step("windows", "list_windows"),
        step("send", "key"),
    ])
    .await;
    // Typing "text" would have gone into the name field. A look, and a tool
    // that never touches the screen, are not part of the list.
    assert_eq!(ran, ["name+", "email+", "save", "windows"]);
    assert_eq!(told.len(), 6, "every call gets an answer");
    for i in [2, 5] {
        assert!(told[i].contains("not_done"), "{}", told[i]);
    }
}

#[tokio::test]
async fn an_app_that_did_not_open_is_not_typed_into() {
    let (ran, _) = answer(vec![failing("open", "control_app"), step("text", "type")]).await;
    assert_eq!(ran, ["open+"]);
}

#[tokio::test]
async fn every_step_but_the_last_knows_that_another_follows() {
    let (ran, _) = answer(vec![
        step("name", "click"),
        step("text", "type"),
        step("send", "key"),
    ])
    .await;
    assert_eq!(ran, ["name+", "text+", "send"]);
}

/// The user took the mouse, or another window came up: nothing failed, but
/// the rest was planned for a screen that is gone.
#[tokio::test]
async fn a_step_that_was_held_back_ends_the_list_too() {
    let held = json!({"id": "held", "action": "click", "fail": "not_done"});
    let (ran, told) = answer(vec![
        call("held", "computer_use", held),
        step("text", "type"),
    ])
    .await;
    assert_eq!(ran, ["held+"]);
    assert!(told[1].contains("not_done"), "{}", told[1]);
}

/// "Save it and close the tab" takes one model call, not two.
#[tokio::test]
async fn the_last_action_carries_the_answer_once_it_is_known_to_have_worked() {
    let last = |worked: bool, say: &str| {
        let args = json!({"id": "tab", "action": "close_tab", "worked": worked, "say": say});
        call("tab", "computer_use", args)
    };
    let look = || step("look", "screenshot");
    for (calls, reply) in [
        (vec![last(true, "Saved and closed.")], "Saved and closed."),
        (
            vec![step("save", "key"), last(true, "Saved and closed.")],
            "Saved and closed.",
        ),
        // Not proved, nothing to say, or something it still wants to read.
        (vec![last(false, "Saved and closed.")], "Done."),
        (vec![last(true, " ")], "Done."),
        (vec![look(), last(true, "Saved and closed.")], "Done."),
        // What another tool came back with has not been read yet.
        (
            vec![
                call("file", "write_file", json!({"id": "file"})),
                last(true, "Saved and closed."),
            ],
            "Done.",
        ),
        (
            vec![step_with("script", "control_app"), last(true, "Saved.")],
            "Done.",
        ),
        (
            vec![failing("save", "computer_use"), last(true, "Saved.")],
            "Done.",
        ),
        (vec![last(true, "Saved."), step("more", "click")], "Done."),
    ] {
        assert_eq!(turn(calls).await.2, reply);
    }
}
