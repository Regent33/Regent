//! A call's likely last words, sent to the model while they may still be
//! talking (`Agent::head_start`).

use super::SessionManager;
use crate::application::{background_task_tool, memory_canary};
use regent_agent::Heard;
use regent_kernel::SessionId;
use regent_tools::infra::computer_use;
use std::sync::Arc;
use std::sync::atomic::Ordering;

impl SessionManager {
    /// Asks the session's model what a turn for `text` would ask. `false`:
    /// nothing was asked, and the turn starts from nothing as always.
    pub async fn head_start(&self, id: &SessionId, text: &str, heard: Heard) -> bool {
        // A command needs no model, and a turn that adds what it remembers
        // asks something else.
        if computer_use::instant(text).is_some() || memory_canary::enabled() {
            return false;
        }
        self.follow_config();
        let (agent, epoch, light, escalate) = {
            let entries = self.entries.lock().await;
            let Some(entry) = entries.get(id) else {
                return false;
            };
            (
                Arc::clone(&entry.agent),
                entry.provider_epoch.load(Ordering::Acquire),
                entry.light.load(Ordering::Acquire),
                entry.escalate_pending.load(Ordering::Acquire),
            )
        };
        // The turn is about to change the model or the tools.
        if epoch != self.routing_epoch() || (light && escalate) {
            return false;
        }
        // Still answering: what they say now is about that answer.
        let Ok(mut agent) = agent.try_lock() else {
            return false;
        };
        let (text, _) = background_task_tool::wrap_prompt(&self.jobs(), text);
        agent.head_start(&text, heard).await
    }
}
