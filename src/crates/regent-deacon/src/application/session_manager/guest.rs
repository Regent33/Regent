//! A platform guest's session: the chat, and nothing of the owner's
//! (`regent_gateway::application::guest`). The gateway's own chats build the
//! same thing in its `guest.rs`.

use super::SessionManager;
use super::lifecycle::SessionKind;
use super::prompt_lines::{artifacts_line, now_line};
use crate::domain::errors::DeaconError;
use crate::domain::ledger::{Ledger, Segment};
use regent_agent::{Agent, SYSTEM_PROMPT};
use regent_gateway::{GUEST_PROMPT, is_guest, keep_guest_tools};
use regent_tools::{ToolCatalog, core_catalog_from_env};
use std::sync::{Arc, OnceLock};

/// Whether `key` is a guest's conversation. A session without a key is the
/// owner's own.
pub(super) fn guest(key: Option<&str>) -> bool {
    key.is_some_and(is_guest)
}

impl SessionManager {
    /// What `make_catalogs_and_prompt` returns, for a guest: no persona,
    /// memory, skills, keys, connectors, board or shell, and nothing to review.
    pub(super) fn guest_catalogs_and_prompt(
        &self,
        key: &str,
        sid_cell: &Arc<OnceLock<String>>,
    ) -> Result<(ToolCatalog, ToolCatalog, Ledger), DeaconError> {
        let mut catalog = core_catalog_from_env().map_err(DeaconError::Core)?;
        self.register_platform_sinks(&mut catalog, Some(key))?;
        // Before `defer`, so `load_tools` can't bring anything back.
        keep_guest_tools(&mut catalog);
        catalog.follow(&self.switches);
        catalog
            .defer(&self.deferred_tools)
            .map_err(DeaconError::Core)?;
        self.add_observers(&mut catalog, sid_cell);
        let ledger = Ledger::new(vec![
            Segment::tier0("system_prompt", SYSTEM_PROMPT),
            Segment::tier0("now_line", now_line(self.now())),
            Segment::tier0("artifacts_line", artifacts_line(Some(key))),
            Segment::tier0("chat_line", self.chat_line(Some(key))),
            Segment::tier0("guest", GUEST_PROMPT),
        ]);
        Ok((catalog, ToolCatalog::new(), ledger))
    }

    /// `agent` with the owner's memory and the review that adds to it, unless
    /// a guest is talking. A scheduled job works with what is known of the
    /// owner and doesn't add to it by itself (ADR-008). A plan, and a task from
    /// a chat, are Regent's own words: the review of what the owner said is
    /// that of the chat, or of the run that follows the plan.
    pub(super) fn with_learning(
        &self,
        agent: Agent,
        kind: SessionKind,
        key: Option<&str>,
        review_catalog: ToolCatalog,
    ) -> Agent {
        if guest(key) || kind == SessionKind::Scheduled {
            return agent;
        }
        let agent = agent.with_graph_memory(Arc::clone(&self.graph));
        if matches!(
            kind,
            SessionKind::CodePlan | SessionKind::CodeTask | SessionKind::CodeCheck
        ) {
            return agent;
        }
        agent.with_background_review(self.review_setup(review_catalog))
    }
}
