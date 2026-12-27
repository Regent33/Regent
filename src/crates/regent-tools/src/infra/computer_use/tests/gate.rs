//! Critic K3: a `target` click the backend cannot make is refused before the
//! owner is asked to approve it (#[path] unit tests).

use super::fakes::{FakeEyes, RecBackend};
use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Clicks in its own coordinates, like CUA.
#[derive(Default)]
struct OwnCoordinates(RecBackend);

#[async_trait]
impl ComputerBackend for OwnCoordinates {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        self.0.act(action).await
    }
    fn native_pixels(&self) -> bool {
        false
    }
}

/// Counts approval requests and denies every one.
#[derive(Default)]
struct Asked(AtomicUsize);

#[async_trait]
impl ApprovalHandler for Asked {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        self.0.fetch_add(1, Ordering::SeqCst);
        ApprovalDecision::Deny
    }
}

#[tokio::test]
async fn a_target_click_on_a_non_native_backend_is_refused_before_approval() {
    let asked = Arc::new(Asked::default());
    let backend = Arc::new(OwnCoordinates::default());
    let tool = ComputerUseTool::new(backend.clone(), Arc::new(FakeEyes::new()));
    let ctx = ToolContext::new(std::env::temp_dir(), asked.clone());

    let out = tool
        .run(json!({"action": "click", "target": "Next"}), &ctx)
        .await
        .unwrap();

    assert!(
        out.contains("native backend") && out.contains("x/y"),
        "{out}"
    );
    assert_eq!(
        asked.0.load(Ordering::SeqCst),
        0,
        "never asked to approve a refusal"
    );
    assert_eq!(*backend.0.last.lock().unwrap(), None, "no input was sent");
    // A click by coordinates is still asked about.
    tool.run(json!({"action": "click", "x": 5, "y": 5}), &ctx)
        .await
        .unwrap();
    assert_eq!(asked.0.load(Ordering::SeqCst), 1);
}

#[test]
fn the_tool_text_says_target_clicks_need_the_native_backend() {
    let tool = definition();
    let target = tool.parameters["properties"]["target"]["description"]
        .as_str()
        .unwrap_or_default();
    assert!(
        tool.description.contains("native backend"),
        "{}",
        tool.description
    );
    assert!(target.contains("native backend"), "{target}");
}
