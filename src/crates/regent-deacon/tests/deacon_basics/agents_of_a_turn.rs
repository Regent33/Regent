//! The agents a chat starts with `delegate_task` follow what the owner set:
//! the model they switched to, and the tools they turned off.

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use regent_deacon::ToolsConfig;
use regent_kernel::{ChatMessage, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Hands each message to one agent and keeps the tools that agent was given.
#[derive(Default)]
struct HandsOver(Mutex<Vec<Vec<String>>>);

#[async_trait]
impl ChatProvider for HandsOver {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let mut reply = ScriptedProvider::text_reply("ok");
        if req.system.contains("focused worker agent") {
            let tools = req.tools.iter().map(|t| t.name.clone()).collect();
            self.0.lock().unwrap().push(tools);
        } else if req
            .messages
            .last()
            .is_some_and(|m| m.tool_call_id.is_none())
        {
            let call = ToolCall {
                id: "c1".into(),
                name: "delegate_task".into(),
                arguments: json!({"goal": "look around"}).to_string(),
            };
            reply.message = ChatMessage::assistant(None, vec![call]);
        }
        Ok(reply)
    }

    fn model(&self) -> &str {
        "hands-over"
    }
}

#[tokio::test]
async fn a_tool_the_owner_turned_off_is_off_for_the_agents_too() {
    let dir = TempDir::new().unwrap();
    let model = Arc::new(HandsOver::default());
    let tools = ToolsConfig {
        disabled: vec!["terminal".into(), "web_fetch".into()],
        ..ToolsConfig::default()
    };
    let provider = Arc::clone(&model) as Arc<dyn ChatProvider>;
    let (sm, _rx) = make_session_manager_with_tools(&dir, provider, tools);
    let sid = sm.create_session().await.unwrap();
    sm.run_turn(&sid, "compare the two designs").await.unwrap();

    let given = model.0.lock().unwrap().clone();
    let [given] = &given[..] else {
        panic!("one agent, got {given:?}");
    };
    let has = |name: &str| given.iter().any(|tool| tool == name);
    assert!(has("read_file"), "{given:?}");
    assert!(!has("terminal") && !has("web_fetch"), "{given:?}");
    // Nor for the jobs that run on a schedule.
    let cron = sm.core_catalog_for("cron").unwrap().names();
    assert!(!cron.iter().any(|tool| tool == "terminal"), "{cron:?}");
}
