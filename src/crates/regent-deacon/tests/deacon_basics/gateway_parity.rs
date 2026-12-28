//! A chat from outside hides the tools the App's chats hide, whatever
//! config.yaml says, except `send_file`: its prompt tells the model to call it
//! for every file. That both programs also ask the same model the same way is
//! `tests/gateway_live/same_model.rs`.

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use regent_deacon::DeaconConfig;
use regent_deacon::domain::contracts::PlatformDelivery;
use regent_kernel::RegentError;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_tools::DeliverySink;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

#[derive(Default)]
struct Listener(Mutex<Vec<BTreeSet<String>>>);

#[async_trait]
impl ChatProvider for Listener {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let tools = req.tools.iter().map(|tool| tool.name.clone()).collect();
        self.0.lock().unwrap().push(tools);
        Ok(ScriptedProvider::text_reply("ok"))
    }
    fn model(&self) -> &str {
        "listener"
    }
}

/// An app that takes messages and files.
struct Nowhere;

#[async_trait]
impl DeliverySink for Nowhere {
    async fn deliver(&self, _: &str, _: &str) -> Result<(), RegentError> {
        Ok(())
    }
    fn targets(&self) -> Vec<String> {
        vec!["slack:C1".to_owned()]
    }
}

impl PlatformDelivery for Nowhere {
    fn sink_for(&self, _: &str) -> Option<Arc<dyn DeliverySink>> {
        Some(Arc::new(Nowhere))
    }
    fn sends_files(&self, _: &str) -> bool {
        true
    }
}

#[tokio::test]
async fn an_outside_chat_hides_what_the_apps_chats_hide() {
    for yaml in [
        "{}",
        "tools:\n  light_profile: false\n",
        // A pinned tool wins over the deferred list; kanban must stay resident.
        "tools:\n  light_profile: false\n  deferred: [weather, terminal, kanban, send_file]\n  pinned: [terminal]\n",
        "tools:\n  disabled: [web_search]\n",
    ] {
        let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
        let dir = TempDir::new().unwrap();
        let listener = Arc::new(Listener::default());
        let provider = Arc::clone(&listener) as Arc<dyn ChatProvider>;
        let (sm, _rx) = make_session_manager_with_tools(&dir, provider, cfg.tools);
        sm.set_platform_delivery(Arc::new(Nowhere));
        let own = sm.create_session().await.unwrap();
        sm.run_turn(&own, "hi").await.unwrap();
        let outside = sm.ensure_keyed_session("slack:C1").await.unwrap();
        sm.run_turn(&outside, "hi").await.unwrap();

        let seen = listener.0.lock().unwrap();
        let more: Vec<_> = seen[1].difference(&seen[0]).cloned().collect();
        let fewer: Vec<_> = seen[0].difference(&seen[1]).cloned().collect();
        assert_eq!(
            (more, fewer),
            (vec!["send_file".to_owned()], vec![]),
            "{yaml}"
        );
    }
}
