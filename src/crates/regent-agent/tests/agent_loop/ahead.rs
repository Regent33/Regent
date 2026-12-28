//! A step done while the user is still talking: once, and the model goes on
//! from it.

use crate::helpers::{ScriptedProvider, text_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, ToolDefinition};
use regent_store::Store;
use regent_tools::{AllowAll, ApprovalHandler, DenyAll, ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// Notes what it was asked to do; a look shows what was there at the time.
#[derive(Clone, Default)]
struct Computer(Arc<Mutex<Vec<String>>>);

impl Computer {
    fn did(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

#[async_trait]
impl ToolExecutor for Computer {
    async fn execute(&self, args: Value, _: &ToolContext) -> Result<String, RegentError> {
        let action = args["action"].as_str().unwrap_or_default().to_owned();
        let mut did = self.0.lock().unwrap();
        let open = did.iter().filter(|a| *a == "open").count();
        did.push(action);
        Ok(match args["name"].as_str() {
            Some("Nothing") => json!({"error": "no such app"}),
            _ => json!({"ok": true, "open_apps": open}),
        }
        .to_string())
    }
}

fn agent(approval: Arc<dyn ApprovalHandler>, replies: &[&str]) -> (Agent, Computer, Arc<Store>) {
    let (computer, store) = (
        Computer::default(),
        Arc::new(Store::open_in_memory().unwrap()),
    );
    let mut catalog = ToolCatalog::new();
    let definition = ToolDefinition {
        name: "computer_use".into(),
        description: "the screen".into(),
        parameters: json!({"type": "object"}),
        toolset: "test".into(),
    };
    catalog
        .register(definition, Arc::new(computer.clone()))
        .unwrap();
    let agent = Agent::new(
        ScriptedProvider::scripted(replies.iter().map(|r| text_response(r)).collect()),
        Arc::new(catalog),
        Arc::clone(&store),
        ToolContext::new(std::env::temp_dir(), approval),
        "system",
        AgentConfig::default(),
    )
    .unwrap();
    (agent, computer, store)
}

fn open(name: &str) -> Value {
    json!({"action": "open", "name": name, "look": false})
}

fn look() -> Value {
    json!({"action": "screenshot", "question": "what is there?"})
}

#[tokio::test]
async fn the_model_goes_on_from_a_step_already_done() {
    let (mut agent, computer, store) = agent(Arc::new(AllowAll), &["Typing."]);
    assert!(agent.prefetch("computer_use", look()).await);
    tokio::task::yield_now().await;
    assert!(agent.step_ahead("computer_use", &open("Notepad")).await);
    // The same words again, a moment later.
    assert!(agent.step_ahead("computer_use", &open("Notepad")).await);
    agent
        .run_turn("Open Notepad and type hello on my screen")
        .await
        .unwrap();
    assert_eq!(
        computer.did().iter().filter(|a| *a == "open").count(),
        1,
        "opened once: {:?}",
        computer.did()
    );
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let calls: Vec<&str> = rows
        .iter()
        .flat_map(|r| &r.message.tool_calls)
        .map(|c| c.arguments.as_str())
        .collect();
    assert_eq!(calls, [open("Notepad").to_string(), look().to_string()]);
    let results: Vec<&str> = rows
        .iter()
        .filter(|r| r.message.tool_call_id.is_some())
        .filter_map(|r| r.message.content.as_deref())
        .collect();
    assert!(
        results[1].contains("\"open_apps\":1"),
        "the look is from after the step: {results:?}"
    );
}

#[tokio::test]
async fn a_command_that_turns_out_to_be_all_they_said_is_not_done_twice() {
    let (mut agent, computer, _store) = agent(Arc::new(AllowAll), &[]);
    let args = open("Notepad");
    assert!(agent.step_ahead("computer_use", &args).await);
    let done = agent
        .run_command("Open Notepad.", "computer_use", &args, "Opening Notepad.")
        .await;
    assert_eq!(done.as_deref(), Some("Opening Notepad."));
    assert_eq!(computer.did(), ["open"]);
    // Said again later, it is a new request.
    agent
        .run_command("Open Notepad.", "computer_use", &args, "Opening Notepad.")
        .await;
    assert_eq!(computer.did(), ["open", "open"]);
}

#[tokio::test]
async fn a_step_that_would_be_asked_about_or_fails_waits_for_the_turn() {
    let (mut asks, computer, _store) = agent(Arc::new(DenyAll), &[]);
    assert!(!asks.step_ahead("computer_use", &open("Notepad")).await);
    assert!(computer.did().is_empty());

    let (mut agent, _computer, store) = agent(Arc::new(AllowAll), &["No such app."]);
    assert!(!agent.step_ahead("computer_use", &open("Nothing")).await);
    agent.run_turn("Open Nothing and wait").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows.len(), 2, "just the words and the answer");
}
