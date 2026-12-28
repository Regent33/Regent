//! Steps on the screen are begun while the model still writes the others.
use crate::helpers::*;
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolDefinition};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Writes one call piece by piece, a moment apart, then the next answers.
struct Writes {
    call: Mutex<Option<Value>>,
    then: Arc<ScriptedProvider>,
    log: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl ChatProvider for Writes {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.then.complete(request).await
    }

    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        _: regent_providers::domain::contracts::DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let Some(args) = self.call.lock().unwrap().take() else {
            return self.then.complete(request).await;
        };
        let heard = |event: Value| request.on_call.as_ref().unwrap().event(&event);
        heard(
            json!({"type": "response.output_item.added", "output_index": 0,
            "item": {"type": "function_call", "name": "computer_use"}}),
        );
        let text = args.to_string();
        for piece in text.as_bytes().chunks(20) {
            tokio::time::sleep(Duration::from_millis(5)).await;
            heard(
                json!({"type": "response.function_call_arguments.delta", "output_index": 0,
                "delta": String::from_utf8_lossy(piece)}),
            );
        }
        self.log.lock().unwrap().push("written".into());
        Ok(tool_call_response(vec![call("c1", "computer_use", args)]))
    }

    fn model(&self) -> &str {
        "writes"
    }
}

/// Notes each step; one on "Broken" fails.
struct Screen(Arc<Mutex<Vec<String>>>);

#[async_trait]
impl ToolExecutor for Screen {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let name = args["target"].as_str().unwrap_or_default().to_owned();
        let more = ctx.steps().is_some_and(|steps| steps.more_follow());
        self.0
            .lock()
            .unwrap()
            .push(format!("{name}{}", if more { "+" } else { "" }));
        Ok(match name.as_str() {
            "Broken" => json!({"error": "it is greyed out", "action": "set Broken"}),
            _ => json!({"ok": true, "action": format!("set {name}"), "done": !more}),
        }
        .to_string())
    }
}

async fn run(call: Value, then: Vec<ChatResponse>) -> (Vec<String>, String, Value) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut catalog = ToolCatalog::new();
    let definition = ToolDefinition {
        name: "computer_use".into(),
        description: "the screen".into(),
        parameters: json!({"type": "object"}),
        toolset: "computer".into(),
    };
    catalog
        .register(definition, Arc::new(Screen(Arc::clone(&log))))
        .unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let provider = Arc::new(Writes {
        call: Mutex::new(Some(call)),
        then: ScriptedProvider::scripted(then),
        log: Arc::clone(&log),
    });
    let (catalog, config) = (Arc::new(catalog), AgentConfig::default());
    let agent = Agent::new(
        provider,
        catalog,
        Arc::clone(&store),
        test_context(),
        "system",
        config,
    );
    let mut agent = agent.unwrap().with_delta_sink(Arc::new(|_: &str| {}));
    let said = agent.run_turn("fill it in").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let mut results = rows.iter().filter(|row| row.message.role == Role::Tool);
    let result = results.next().unwrap().message.content.clone().unwrap();
    assert!(results.next().is_none(), "one call, one answer");
    let log = log.lock().unwrap().clone();
    (log, said, serde_json::from_str(&result).unwrap())
}

fn set(target: &str) -> Value {
    json!({"action": "set", "target": target, "text": "x"})
}

fn form(targets: &[&str]) -> Value {
    let mut call = set(targets[0]);
    call["say"] = json!("Filled it in.");
    call["then"] = targets[1..].iter().map(|t| set(t)).collect();
    call
}

#[tokio::test]
async fn the_first_steps_are_done_before_the_last_is_written() {
    let (log, said, result) = run(form(&["Name", "City", "Guests", "Date"]), vec![]).await;
    let written = log.iter().position(|line| line == "written").unwrap();
    assert!(written >= 2, "{log:?}");
    let steps: Vec<_> = log.iter().filter(|line| *line != "written").collect();
    assert_eq!(
        steps,
        ["Name+", "City+", "Guests+", "Date"],
        "each once, in order"
    );
    assert_eq!(
        said, "Filled it in.",
        "and the words that came with it end the turn"
    );
    let done = json!(["set Name", "set City", "set Guests"]);
    assert_eq!(
        (&result["steps_done"], &result["done"]),
        (&done, &json!(true))
    );
}

#[tokio::test]
async fn a_step_that_fails_early_is_the_last_one() {
    let more = vec![text_response("The city is greyed out.")];
    let (log, said, result) = run(form(&["Name", "Broken", "Guests", "Date"]), more).await;
    let steps: Vec<_> = log.iter().filter(|line| *line != "written").collect();
    assert_eq!(steps, ["Name+", "Broken+"]);
    assert_eq!(said, "The city is greyed out.");
    assert_eq!(result["error"], "it is greyed out");
    assert_eq!(result["steps_done"], json!(["set Name"]));
    assert_eq!(result["steps_never_done"], 2);
}
