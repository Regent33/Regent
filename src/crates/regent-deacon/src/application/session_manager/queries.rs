//! Read/query accessors plus the interrupt. What the owner answers to a card
//! is in `answers`.

use super::SessionManager;
use crate::domain::errors::DeaconError;
use regent_kernel::SessionId;
use regent_store::SessionMeta;
use std::sync::Arc;

impl SessionManager {
    /// Live-reload hook for `tools.auto_approve` and `tools.ask_before_final`
    /// (`config.set` path). Every session's handler shares them, so a flip
    /// applies mid-session.
    pub fn set_asking(&self, tools: &crate::domain::config::ToolsConfig) {
        self.asking.set(tools.auto_approve, tools.ask_before_final);
    }

    /// Records what the connected client can render, from `session.create`'s
    /// optional `capabilities`. One-way: a client that has ever declared
    /// `questions` keeps the capability for the life of the connection, so a
    /// later `session.create` from an internal caller that omits the field
    /// cannot silently downgrade an open surface back to numbered text.
    pub fn declare_capabilities(&self, capabilities: &[String]) {
        if capabilities.iter().any(|c| c == "questions") {
            self.client_supports_questions
                .store(true, std::sync::atomic::Ordering::Release);
        }
        if capabilities.iter().any(|c| c == "one_answer") {
            self.one_answer
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }

    /// The client takes one answer and closes the engine (`regent ask`). A
    /// background job died with it, after "it is in production" (2026-12-28).
    pub(super) fn ends_with_the_answer(&self) -> bool {
        self.one_answer.load(std::sync::atomic::Ordering::Acquire)
    }

    /// True when the connected client declared it can render question cards.
    #[must_use]
    pub fn client_supports_questions(&self) -> bool {
        self.client_supports_questions
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// The tree a LIVE session's tools, git operations, and file panel act on:
    /// its opened workspace when it has one, else the manager's own cwd. `None`
    /// only when the session isn't live (never created/resumed this process) —
    /// callers surface that as "unknown session" rather than guessing a root.
    pub async fn workspace_root(&self, session_id: &SessionId) -> Option<std::path::PathBuf> {
        let entries = self.entries.lock().await;
        let entry = entries.get(session_id)?;
        Some(entry.workspace.clone().unwrap_or_else(|| self.cwd.clone()))
    }

    /// The folder the user opened for a LIVE session, `None` when it runs in
    /// the deacon's default cwd (or isn't live). What a background worker the
    /// session starts inherits, so the worker works in the same tree.
    pub async fn opened_workspace(&self, session_id: &SessionId) -> Option<std::path::PathBuf> {
        self.entries.lock().await.get(session_id)?.workspace.clone()
    }

    /// Where background jobs keep their undo copies: `$REGENT_HOME/jobs`
    /// unless `set_jobs_dir` pointed it elsewhere (tests use a temp dir).
    #[must_use]
    pub fn jobs_dir(&self) -> std::path::PathBuf {
        let home = || crate::application::http_serve::regent_home().join("jobs");
        self.jobs_dir.get().cloned().unwrap_or_else(home)
    }

    /// Points job undo copies at `dir`. First call wins.
    pub fn set_jobs_dir(&self, dir: std::path::PathBuf) {
        let _ = self.jobs_dir.set(dir);
    }

    /// Whether that root is the deacon's default rather than a folder the user
    /// opened — the panel shows the sandbox differently from a real project.
    pub async fn workspace_is_default(&self, session_id: &SessionId) -> Option<bool> {
        let entries = self.entries.lock().await;
        Some(entries.get(session_id)?.workspace.is_none())
    }

    pub async fn interrupt(&self, session_id: &SessionId) -> bool {
        let arc = {
            let entries = self.entries.lock().await;
            entries.get(session_id).map(|e| Arc::clone(&e.interrupt))
        };
        if let Some(arc) = arc
            && let Some(token) = arc.lock().await.as_ref()
        {
            token.cancel();
            return true;
        }
        false
    }

    pub fn list_sessions(&self, limit: usize) -> Result<Vec<SessionMeta>, DeaconError> {
        self.store.list_sessions(limit).map_err(DeaconError::Store)
    }

    /// The backing store — read access for callers (tests, the tiering
    /// acceptance suite) that need to seed or inspect ledger rows directly.
    #[must_use]
    pub fn store_handle(&self) -> &Arc<regent_store::Store> {
        &self.store
    }

    // ── Session organization (rename/pin/archive/delete) ────────────────────
    // Each returns whether the session row exists (delete: whether it existed).

    pub fn rename_session(&self, id: &SessionId, title: &str) -> Result<bool, DeaconError> {
        self.store
            .rename_session(id, Some(title))
            .map_err(DeaconError::Store)
    }

    pub fn set_session_pinned(&self, id: &SessionId, pinned: bool) -> Result<bool, DeaconError> {
        self.store
            .set_session_pinned(id, pinned)
            .map_err(DeaconError::Store)
    }

    pub fn set_session_archived(
        &self,
        id: &SessionId,
        archived: bool,
    ) -> Result<bool, DeaconError> {
        self.store
            .set_session_archived(id, archived)
            .map_err(DeaconError::Store)
    }

    pub fn delete_session(&self, id: &SessionId) -> Result<bool, DeaconError> {
        let deleted = self.store.delete_session(id)?;
        // Only for a chat that was there: `id` is a client's word.
        if deleted {
            self.forget_turn_files(id);
        }
        Ok(deleted)
    }

    /// Stored transcript in append order — powers `session.history` (chat
    /// surfaces re-render past messages on resume).
    pub fn session_history(
        &self,
        id: &regent_kernel::SessionId,
    ) -> Result<Vec<regent_store::StoredMessage>, DeaconError> {
        self.store.get_conversation(id).map_err(DeaconError::Store)
    }

    /// Count of sessions currently live in memory (for the `status` surface).
    pub async fn active_sessions(&self) -> usize {
        self.entries.lock().await.len()
    }
}
