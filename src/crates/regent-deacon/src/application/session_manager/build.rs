//! Session construction helpers: provider/model selection, tool-catalog +
//! system-prompt assembly, background-review setup, the streaming delta sink,
//! and registry-entry wrapping. Called by the lifecycle code in `mod.rs`.

use super::SessionManager;
use super::drawing_line::drawing_line;
use super::lifecycle::SessionKind;
use super::prompt_lines::{artifacts_line, cap_tier1, now_line, voice_line, voice_session_active};
use crate::domain::errors::DeaconError;
use crate::domain::ledger::{Ledger, Segment};
use regent_agent::{AgentConfig, CAPABILITIES, SYSTEM_PROMPT};
use regent_kernel::RegentError;
use regent_providers::ChatProvider;
use regent_tools::{
    ToolCatalog, register_review_memory_tools, register_review_persona_tool,
    register_review_skill_tools,
};
use std::sync::{Arc, OnceLock};

/// Board every deacon session shares (multi-tenant boards come with P6's
/// dispatcher); the agent is its own worker until then.
pub(super) const DEACON_BOARD: &str = "default";

#[path = "thinking.rs"]
mod thinking;
#[path = "tool_residency.rs"]
mod tool_residency;
use tool_residency::{AUTO_TIER_WINDOW_DAYS, LIGHT_PINNED, must_stay_resident, unearned};

/// The stored `source` for a session of this kind. Only `Chat` is a session a
/// PERSON opened; the rest are children the agent spawns for itself (a
/// `background_task` job, a `code_task` plan/execute run). They persist so they
/// stay inspectable, but a distinct source is what lets the session rail keep
/// them out of the user's chat list — stamped `deacon` they were
/// indistinguishable from a real chat, so kicking off a `background_task` made
/// a "deacon · 44e848" row appear as if Regent had opened a chat with itself.
#[must_use]
pub(super) fn source_for(kind: SessionKind) -> &'static str {
    match kind {
        SessionKind::Chat => "deacon",
        SessionKind::Background => "background",
        SessionKind::Scheduled => "cron",
        SessionKind::CodePlan | SessionKind::CodeExecute => "code",
    }
}

/// [`source_for`], but a chat from outside is stored under its messaging app, so
/// the App lists it there and not among the owner's own chats.
pub(super) fn source_of(kind: SessionKind, key: Option<&str>) -> String {
    match key {
        Some(key) if kind == SessionKind::Chat => super::outside::platform_of(key),
        _ => source_for(kind),
    }
    .to_owned()
}

impl SessionManager {
    pub(super) fn agent_config(
        &self,
        kind: SessionKind,
        key: Option<&str>,
        sid_cell: &Arc<OnceLock<String>>,
    ) -> AgentConfig {
        let source = source_of(kind, key);
        // SPL P2 cadence gate: resolve the prompt-cache policy from the session
        // SOURCE once at build (the study is the source of truth — see
        // `domain::cache_policy`). `deacon` sessions chain (mean 10.7 turns) so
        // they earn 5m breakpoints; review/delegate/unknown get none.
        let policy = crate::domain::cache_policy::cache_policy_for_source;
        let cache_policy = policy(&source).or_else(|| policy(source_for(kind)));
        let (ultra, thinking_sink) = self.thinking_for(kind, key, sid_cell);
        let quick = kind == SessionKind::Chat && voice_session_active();
        AgentConfig {
            // The price is set aside up front. A spoken answer is short, but a
            // document written on a call has to fit too.
            max_output_tokens: quick.then_some(16_000),
            cache_policy,
            source,
            ultra,
            thinking_sink,
            quick,
            summary_model: self.side_model(|models| &models.summary),
            ..self.template()
        }
    }

    /// Builds a provider for the current model (a fresh instance per session).
    pub(crate) fn provider(&self) -> Arc<dyn ChatProvider> {
        self.provider_for(None)
    }

    pub(super) fn provider_for_model(&self, model: &str) -> Arc<dyn ChatProvider> {
        (self.provider_factory)(model)
    }

    /// Assembles the session's tool catalogs and its system prompt AS A LEDGER
    /// (SPL §3.1): the same bytes as ever — `ledger.render()` reproduces the
    /// historical `format!` concatenation exactly — but each segment now
    /// carries its stability tier so per-turn telemetry can catch a
    /// cache-busting regression the day it's introduced. The caller seals the
    /// ledger once the catalog is final and renders the prompt from it.
    pub(super) async fn make_catalogs_and_prompt(
        &self,
        provider: &Arc<dyn ChatProvider>,
        sid_cell: &Arc<OnceLock<String>>,
        conversation_key: Option<&str>,
        skill_overlay: Option<&str>,
        light: bool,
        worker: bool,
    ) -> Result<(ToolCatalog, ToolCatalog, Ledger), DeaconError> {
        if let Some(key) = conversation_key.filter(|key| regent_gateway::is_guest(key)) {
            return self.guest_catalogs_and_prompt(key, sid_cell);
        }
        let mut catalog = self
            .build_main_catalog(provider, sid_cell, conversation_key)
            .await?;
        catalog.follow(&self.switches);
        // A background worker cannot start workers (T2): the 2026-11-19 worker
        // called `background_task` itself. Before `defer`, so the `load_tools`
        // index never advertises it either.
        // Nor can an outside chat: a job's result is told to the owner, so
        // nobody there would ever hear it (ADR-050).
        // Nor a client that closes the engine with the answer.
        if worker || conversation_key.is_some() || self.ends_with_the_answer() {
            catalog.disable(&["background_task".to_owned()]);
        }
        // ADR-038: `light` ignores config `tools.deferred`/auto-tier and the
        // `pinned_tools` safety valve below — LIGHT_PINNED is the light
        // profile's OWN minimal pinned set, deliberately narrower than the
        // config-pinned list (e.g. `read_file`/`terminal` stay resident for
        // `full` but defer under `light`). Set by `fixed_prefix_for` for
        // measurement (P0) and, since P1, by `create_session_keyed` for real
        // plain-chat sessions (`tools.light_profile` gates it).
        let deferred = if light {
            catalog
                .names()
                .into_iter()
                .filter(|n| !LIGHT_PINNED.contains(&n.as_str()))
                .collect()
        } else {
            // Token efficiency: withhold rare tools' schemas until loaded
            // (config `tools.deferred`; capability preserved via `load_tools`),
            // plus adaptive tiering (SPL §3.5): tools with no recorded use in
            // the last 30 days are deferred too — residency is earned by
            // usage, so catalog growth is pay-when-used. Pinned tools never
            // defer. Computed ONCE here, so the deferred set is stable for
            // the session (a mid-session change would bust the Tier-0 cache).
            let mut deferred = self.deferred_tools.clone();
            // Fail-open: a store read error skips auto-tiering (full catalog).
            if self.auto_tier
                && let Ok(used) = self.store.tool_use_counts(AUTO_TIER_WINDOW_DAYS)
            {
                let turns = self
                    .store
                    .assistant_turns(AUTO_TIER_WINDOW_DAYS)
                    .unwrap_or(0);
                let names = catalog.definitions().into_iter().map(|d| d.name);
                for name in unearned(names, &used, turns, self.auto_tier_min_share) {
                    if !deferred.contains(&name) {
                        deferred.push(name);
                    }
                }
                tracing::debug!(
                    turns,
                    deferred = deferred.len(),
                    "tool residency priced against turns"
                );
            }
            deferred.retain(|n| !self.pinned_tools.contains(n));
            deferred
        };
        // A tool the prompt REQUIRES cannot be deferred. This protects kanban's
        // unconditional task rule and computer_use's direct automation rule
        // from both stale user config and adaptive tiering.
        let voice_session = voice_session_active();
        let mut deferred = deferred;
        deferred
            .retain(|name| !must_stay_resident(name, voice_session, conversation_key.is_some()));
        catalog.defer(&deferred).map_err(DeaconError::Core)?;
        self.add_observers(&mut catalog, sid_cell);

        let mut review_catalog = ToolCatalog::new();
        register_review_memory_tools(
            &mut review_catalog,
            Arc::clone(&self.graph),
            Arc::clone(&self.store),
        )
        .map_err(DeaconError::Core)?;
        register_review_skill_tools(&mut review_catalog, Arc::clone(&self.skills))
            .map_err(DeaconError::Core)?;
        register_review_persona_tool(&mut review_catalog, Arc::clone(&self.store))
            .map_err(DeaconError::Core)?;

        let skills_index = self
            .skills
            .render_index()
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)?;
        let memory_block = self
            .graph
            .render_prompt_block()
            .map_err(RegentError::from)
            .map_err(DeaconError::Core)?;
        // W3 step 1: record what this block costs per session. Opt-in, and a
        // no-op otherwise.
        crate::application::memory_shadow::record_block_cost(&self.graph);
        // Segment order and separators must stay byte-identical to the former
        // `format!("{SYSTEM_PROMPT}{now}{artifacts}{persona}\n\n{CAPABILITIES}
        // \n\n{skills}\n\n{memory}{voice}")` — separators ride the segment they
        // precede. Env-derived lines are Tier 0 because the env is read once at
        // spawn; a "fix" to live wall-clock would bust the cache every turn.
        let mut segments = vec![
            Segment::tier0("system_prompt", SYSTEM_PROMPT),
            Segment::tier0("now_line", now_line(self.now())),
            Segment::tier0("artifacts_line", artifacts_line(conversation_key)),
            Segment::tier1("persona", self.store.persona_block()),
            Segment::tier0("capabilities", format!("\n\n{CAPABILITIES}")),
            Segment::tier1("skills_index", format!("\n\n{skills_index}")),
            Segment::tier1("memory", format!("\n\n{memory_block}")),
            // Trailing so it's the most salient — overrides text-formatting habits
            // for voice sessions; empty (no-op) for text chat.
            Segment::tier0("voice_line", voice_line()),
            // Empty everywhere but in the App, which draws them.
            Segment::tier0("drawing_line", drawing_line(conversation_key)),
            Segment::tier0("chat_line", self.chat_line(conversation_key)),
            // Wave 1c harness-skill seam: a named skill's body, appended for
            // `code.plan`/`code.start` sessions at build (the prompt is frozen
            // per session). Empty (byte-identical render) for every other path.
            Segment::tier0("code_skill", skill_overlay.unwrap_or_default()),
        ];
        let shell = self.vm_prompt(conversation_key.is_some()).await;
        if !shell.is_empty() {
            segments.push(Segment::tier0("vm_shell", shell));
        }
        // ADR-038 P1: the light profile LEADS with a one-line header so
        // implicit-cache providers (which route on a hash of roughly the
        // first 256 tokens) keep two independent warm caches for the two
        // profiles. Light-only — the full profile's bytes never shift, so
        // existing sessions' caches and the SPL prefix tests stay untouched.
        if light {
            segments.insert(0, Segment::tier0("profile_header", "profile: light\n\n"));
        }
        let ledger = Ledger::new(cap_tier1(segments));
        Ok((catalog, review_catalog, ledger))
    }
}

#[cfg(test)]
#[path = "tests/build.rs"]
mod tests;
