//! A card's agent looks at its last change before the card goes on (ADR-062).

use super::tests::{runner, task};
use super::*;
use regent_providers::{ChatRequest, ChatResponse, ProviderError};
use serde_json::json;

/// Writes a file, says "done", and after that repeats what it was told.
struct Hasty(std::sync::atomic::AtomicUsize);

#[async_trait]
impl ChatProvider for Hasty {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let call = regent_kernel::ToolCall {
            id: "c1".into(),
            name: "write_file".into(),
            arguments: json!({ "path": "tower.py" }).to_string(),
        };
        let step = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let told = req.messages.last().and_then(|m| m.content.clone());
        let (said, calls) = match step {
            0 => (None, vec![call]),
            1 => (Some("done".to_owned()), vec![]),
            _ => (told, vec![]),
        };
        Ok(ChatResponse {
            message: regent_kernel::ChatMessage::assistant(said, calls),
            usage: or_core::TokenUsage::default(),
            finish_reason: None,
        })
    }
    fn model(&self) -> &str {
        "hasty"
    }
}

#[tokio::test]
async fn an_agent_that_changed_something_last_looks_before_its_card_goes_on() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut runner = runner(store);
    runner.provider = Arc::new(Hasty(Default::default()));
    let report = runner.run(&task(None)).await.unwrap();
    assert!(report.starts_with("[Goal check"), "{report}");
    assert!(report.contains("`write_file`"), "{report}");
}
