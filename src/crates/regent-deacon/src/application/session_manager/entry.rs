//! Wire session state, background reviewers and streamed updates.
use super::{SessionManager, hooks::SessionEntry};
use crate::domain::{entities::RpcNotification, ledger::Ledger};
use regent_agent::{Agent, ReviewSetup};
use regent_skills::REVIEW_SYSTEM_PROMPT;
use regent_tools::ToolCatalog;
use serde_json::json;
use std::sync::{Arc, OnceLock};
use tokio::sync::Mutex;

impl SessionManager {
    pub(super) fn review_setup(&self, review_catalog: ToolCatalog) -> ReviewSetup {
        // `model.review`: route the learning loop to a designated (stronger)
        // model instead of whatever serves the chat — a weak chat model
        // grading its own sessions reliably says "Nothing to save".
        let provider = self
            .review_model
            .lock()
            .unwrap()
            .as_ref()
            .filter(|model| !model.trim().is_empty()) // blank == inherit
            .map(|model| (self.provider_factory)(model));
        ReviewSetup {
            catalog: Arc::new(review_catalog),
            system_prompt: REVIEW_SYSTEM_PROMPT.to_owned(),
            max_iterations: 8,
            // ~2-4 exchanges per review batch instead of one review per turn
            // (the 800-sessions/2wk flood, handoff 2026-07-13).
            min_new_messages: 8,
            provider,
        }
    }

    // Registry wiring: every field of one SessionEntry arrives explicitly, same
    // as `SessionManager::new`. Bundling them into a params struct would only
    // move the same list one indirection away.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn make_entry(
        &self,
        agent: Agent,
        approval_pending: Arc<Mutex<Option<super::hooks::ApprovalTx>>>,
        ledger: Ledger,
        light: bool,
        escalate_pending: Arc<std::sync::atomic::AtomicBool>,
        conversation_key: Option<&str>,
        workspace: Option<std::path::PathBuf>,
    ) -> SessionEntry {
        let context_notes = agent.context_notes();
        let early_tools = agent.early_tools();
        SessionEntry {
            agent: Arc::new(Mutex::new(agent)),
            interrupt: Arc::new(Mutex::new(None)),
            approval_pending,
            provider_epoch: Arc::new(std::sync::atomic::AtomicU64::new(self.routing_epoch())),
            ledger: Arc::new(ledger),
            light: Arc::new(std::sync::atomic::AtomicBool::new(light)),
            escalate_pending,
            conversation_key: conversation_key.map(str::to_owned),
            last_turn_at: Arc::new(std::sync::atomic::AtomicU64::new(super::now_epoch())),
            workspace,
            canary_seen: Arc::default(),
            context_notes,
            early_tools,
        }
    }

    /// Builds a delta sink that forwards streamed assistant text as
    /// `message.delta` notifications. Reads the session id from the cell at
    /// emit time, so it works even though the id is filled after construction.
    pub(super) fn delta_sink(&self, sid_cell: &Arc<OnceLock<String>>) -> regent_agent::DeltaSink {
        let sid_cell = Arc::clone(sid_cell);
        let out_tx = self.out_tx.clone();
        Arc::new(move |fragment: &str| {
            let sid = sid_cell.get().cloned().unwrap_or_default();
            let notif = RpcNotification::new(
                "message.delta",
                json!({ "session_id": sid, "text": fragment }),
            );
            if let Ok(line) = serde_json::to_string(&notif) {
                out_tx.send(line).ok();
            }
        })
    }
}
