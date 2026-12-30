//! Who wrote what in a session (ADR-051): the owner's own words, and text that
//! reached it from elsewhere. Said before the turn that carries them.

use super::SessionManager;
use crate::domain::errors::DeaconError;
use regent_agent::Agent;
use regent_graph::Kept;
use regent_kernel::SessionId;
use regent_store::PendingWriteRow;
use std::sync::Arc;

#[path = "steering.rs"]
mod steering;

impl SessionManager {
    /// A person typed or said `words`. Never for a job, a rewrite of a
    /// command, a note Regent adds, or an outside chat's guest.
    pub async fn owner_says(&self, session_id: &SessionId, words: &str) {
        if let Some(agent) = self.agent_of(session_id).await {
            agent.lock().await.owner_says(words);
        }
    }

    /// `text` in the coming turn was written by something else: `from`.
    pub async fn heard(&self, session_id: &SessionId, from: &'static str, text: &str) {
        if let Some(agent) = self.agent_of(session_id).await {
            agent.lock().await.heard(from, text);
        }
    }

    /// Whether anything from outside was read in this session. Unknown is yes.
    pub(crate) async fn read_from_outside(&self, session_id: &SessionId) -> bool {
        match self.agent_of(session_id).await {
            Some(agent) => agent.lock().await.has_read().1.is_some(),
            None => true,
        }
    }

    /// `words` are selected in `file` in the editor. From Downloads, or marked
    /// by Windows, they go along with the owner's words and aren't theirs
    /// (blind test, 2026-12-28).
    pub async fn selected(&self, session_id: &SessionId, file: &str, words: &str) {
        let folder = self.workspace_root(session_id).await.unwrap_or_default();
        if let Some(from) = regent_tools::file_of_a_stranger(&folder, file) {
            self.heard(session_id, from, words).await;
        }
    }

    /// An exchange with a live voice model joins the conversation, and names it
    /// when it was the first (see `Agent::record`).
    pub async fn record(
        &self,
        session_id: &SessionId,
        said: &str,
        answered: &str,
    ) -> Result<(), DeaconError> {
        let first = Self::should_generate_title(
            self.session_has_title(session_id),
            self.prior_user_turns(session_id),
        );
        let agent = self.known(session_id).await?;
        agent.lock().await.record(said, answered).await?;
        if first {
            let opening = super::exchange_snippet(said, answered);
            self.generate_title(session_id.clone(), opening).await;
        }
        Ok(())
    }

    /// Everything Regent knows about the person, for an agent that may read it.
    pub(crate) fn owner_memory(&self) -> String {
        let memory = self.graph.render_prompt_block().unwrap_or_else(|error| {
            tracing::warn!(%error, "an agent works without the owner's memory");
            String::new()
        });
        format!("{}\n\n{memory}", self.store.about_block())
    }

    /// The agent of a session that is open here, or the error that it isn't.
    pub(super) async fn known(
        &self,
        session_id: &SessionId,
    ) -> Result<Arc<tokio::sync::Mutex<Agent>>, DeaconError> {
        let agent = self.agent_of(session_id).await;
        agent.ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))
    }

    pub(super) async fn agent_of(
        &self,
        session_id: &SessionId,
    ) -> Option<Arc<tokio::sync::Mutex<Agent>>> {
        let entries = self.entries.lock().await;
        entries
            .get(session_id)
            .map(|entry| Arc::clone(&entry.agent))
    }

    /// Does what the owner just approved. A call that fails goes back on the
    /// list, so an approval never loses it.
    pub(super) fn run_held(&self, row: &PendingWriteRow) -> Result<String, String> {
        match regent_tools::run_held(row, &self.graph, &self.store, &self.skills) {
            Ok(Kept::ToLookUp) => Ok(format!("fact:{}", row.name)),
            Ok(Kept::Entry) => Ok(format!("{}:{}", row.kind, row.name)),
            Err(error) => {
                if let Err(lost) = self.store.enqueue_pending_write(row) {
                    tracing::warn!(%lost, tool = row.name, "an approved save could not go back");
                }
                Err(error)
            }
        }
    }
}
