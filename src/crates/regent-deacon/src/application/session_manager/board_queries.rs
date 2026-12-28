//! Workspace directory queries: persona, agents, skills, session search,
//! and model-routing accessors. Split from `queries.rs` (file-size
//! rule) — same `SessionManager`, extension `impl`.

use super::SessionManager;
use crate::domain::errors::DeaconError;
use regent_kernel::RegentError;
use regent_store::SearchHit;
use std::sync::atomic::Ordering;

#[path = "agents.rs"]
mod agents;

impl SessionManager {
    pub fn persona_get(&self, key: &str) -> Result<String, DeaconError> {
        self.store.get_persona(key).map_err(DeaconError::Store)
    }

    pub fn persona_set(&self, key: &str, content: &str) -> Result<(), DeaconError> {
        self.store
            .set_persona(key, content)
            .map_err(DeaconError::Store)
    }

    /// (all profiles, active name) — `default` always present and first.
    pub fn profile_list(&self) -> Result<(Vec<String>, String), DeaconError> {
        let profiles = self.store.list_profiles().map_err(DeaconError::Store)?;
        Ok((profiles, self.store.active_profile()))
    }

    pub fn profile_create(&self, name: &str) -> Result<(), DeaconError> {
        self.store.create_profile(name).map_err(DeaconError::Store)
    }

    /// Switches the active profile. New sessions pick it up at build; running
    /// ones keep their frozen prompt (same rule as every prompt input).
    pub fn profile_switch(&self, name: &str) -> Result<(), DeaconError> {
        self.store.switch_profile(name).map_err(DeaconError::Store)
    }

    // ── Named agents ──────────────────────────────────────────────────────────
    pub fn skills_list(&self) -> Result<Vec<regent_skills::SkillSummary>, DeaconError> {
        self.skills
            .list()
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn skills_list_archived(&self) -> Result<Vec<regent_skills::SkillSummary>, DeaconError> {
        self.skills
            .list_archived()
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn skill_view(&self, name: &str) -> Result<regent_skills::SkillRecord, DeaconError> {
        self.skills
            .view(name)
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn skill_create(
        &self,
        name: &str,
        description: &str,
        body: &str,
    ) -> Result<(), DeaconError> {
        self.skills
            .create(name, description, body, "user")
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn skill_archive(&self, name: &str) -> Result<(), DeaconError> {
        self.skills
            .archive(name)
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn skill_unarchive(&self, name: &str) -> Result<(), DeaconError> {
        self.skills
            .unarchive(name)
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)
    }

    pub fn search_sessions(&self, query: &str, limit: u32) -> Result<Vec<SearchHit>, DeaconError> {
        self.store
            .search_messages(query, limit)
            .map_err(DeaconError::Store)
    }

    /// The person's own chats that have all of `words`, each once.
    pub fn search_chats(&self, words: &str, limit: u32) -> Result<Vec<SearchHit>, DeaconError> {
        self.store
            .search_chats(words, limit as usize)
            .map_err(DeaconError::Store)
    }

    // ── Model selection ─────────────────────────────────────────────────────

    /// The active model for new sessions (the `model.get` RPC surface).
    #[must_use]
    pub fn model(&self) -> String {
        self.current_model.lock().unwrap().clone()
    }

    /// Whether this program holds on to its model when the main one changes.
    pub fn keep_model(&self, own: bool) {
        self.own_model.store(own, Ordering::Relaxed);
    }

    #[must_use]
    pub fn keeps_model(&self) -> bool {
        self.own_model.load(Ordering::Relaxed)
    }

    /// Switches the active model. New sessions build on it immediately; open
    /// sessions pick it up on their next turn via the routing epoch (the
    /// cached prompt prefix is sacrificed — the user asked to switch). Emits
    /// a `model.changed` notification so every surface showing the active
    /// model (composer pill, status bar) updates without re-probing.
    pub fn set_model(&self, model: impl Into<String>) {
        let model = model.into();
        *self.current_model.lock().unwrap() = model.clone();
        self.bump_routing();
        let notification = crate::domain::entities::RpcNotification::new(
            "model.changed",
            serde_json::json!({"model": model}),
        );
        if let Ok(line) = serde_json::to_string(&notification) {
            self.out_tx.send(line).ok();
        }
    }

    /// Current routing epoch — sessions stamped below it rebuild their
    /// provider on their next turn.
    pub(super) fn routing_epoch(&self) -> u64 {
        self.routing_epoch
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// Marks every open session's provider stale (model/key/config changed).
    /// Called by `set_model` and the dispatcher's config/env reload path.
    pub fn bump_routing(&self) {
        self.routing_epoch
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }

    // ── Memory write-approval (the §10.2 human gate) ────────────────────────
}
