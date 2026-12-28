//! Who says yes in a scheduled job: Auto mode, and otherwise nobody.

use super::Asking;
use regent_tools::{ApprovalDecision, ApprovalHandler};
use std::sync::Arc;

pub(super) struct Unattended(pub(super) Arc<Asking>);

fn no(why: &str) -> ApprovalDecision {
    ApprovalDecision::DenyWithFeedback(format!(
        "Not done: {why} Go on with the rest, and say in your answer what was left out and why."
    ))
}

/// Money keeps the trait's own answer: only a person's yes counts.
#[async_trait::async_trait]
impl ApprovalHandler for Unattended {
    async fn request(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        if self.0.auto() {
            return ApprovalDecision::Approve;
        }
        no(
            "this needs the user's permission, and nobody is here to give it. With Auto mode on \
             (Settings, or `regent auto on`), scheduled jobs may do it.",
        )
    }

    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if self.0.before_final() {
            return no("it can't be undone, and the user wants to be asked before that.");
        }
        self.request(tool, action, reason).await
    }

    fn asks_only_before_final(&self) -> bool {
        self.0.before_final()
    }

    fn approves_alone(&self) -> bool {
        self.0.auto()
    }
}
