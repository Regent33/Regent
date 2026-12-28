//! The agent: a frozen-prompt session over a provider + tool catalog. This
//! module owns construction (fresh/resume), the streaming/cancel handles, and
//! the field layout; `turn` owns the run loop. Compression and post-turn
//! review live in `lifecycle`/`review` (also `impl Agent`).

mod ahead;
mod between_steps;
mod command;
mod context_notes;
mod early_tools;
mod head_start;
mod outside;
mod prefetch;
mod record;
mod resume;
mod rewind;
mod telemetry;
mod turn;

pub use between_steps::{ProviderRefresh, Said, StepGate};
pub use head_start::Heard;
pub use rewind::Back;
pub use {context_notes::ContextNotes, early_tools::EarlyTools, telemetry::TurnTimings};

use crate::domain::config::AgentConfig;
use crate::domain::prompts::SystemPrompt;
use regent_kernel::{RegentError, SessionId, Transcript};
use regent_providers::ChatProvider;
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use tokio_util::sync::CancellationToken;

/// Streamed assistant-text deltas; the deacon sends each as `message.delta`.
pub type DeltaSink = Arc<dyn Fn(&str) + Send + Sync>;

pub struct Agent {
    pub(crate) provider: Arc<dyn ChatProvider>,
    pub(crate) catalog: Arc<ToolCatalog>,
    pub(crate) store: Arc<Store>,
    pub(crate) tool_context: ToolContext,
    pub(crate) config: AgentConfig,
    pub(crate) session_id: SessionId,
    pub(crate) transcript: Transcript,
    /// Always carries the constitution: its type can't be made without it.
    /// Frozen at construction; only a compression split starts a child session
    /// with a new one.
    pub(crate) system_prompt: SystemPrompt,
    pub(crate) cancel: CancellationToken,
    /// Model calls made by the current/last turn (reproducibility ledger).
    pub(crate) turn_api_calls: u32,
    /// Tokens of the current/last turn and of the agents it started: for the
    /// limit, and shown to the owner. An agent counts with its turn.
    pub(crate) spent: crate::application::delegation::share::Spent,
    /// Gap L2: the current/last turn hit its budget and ended with a wrap-up
    /// summary — the turns ledger records `budget_exhausted` even though the
    /// turn returns `Ok`.
    pub(crate) last_turn_budget_exhausted: bool,
    /// Gap C4 circuit breaker: a compression pass did not get back under the
    /// threshold, so more would only split sessions. Open for the whole session.
    pub(crate) compression_broken: bool,
    /// Prompt tokens the provider reported for the turn's final model request
    /// (`context_usage()` estimates the next one).
    pub(crate) last_request_input_tokens: Option<u32>,
    /// The same turn's prompt-cache use, as reported. `None`: no call did.
    pub(crate) last_turn_cache_read: Option<u32>,
    pub(crate) last_turn_cache_write: Option<u32>,
    /// Episode capture on compression; the memory tools come from the catalog.
    pub(crate) graph: Option<Arc<regent_graph::GraphMemory>>,
    /// Optional learning loop (post-turn background review fork).
    pub(crate) review: Option<Arc<crate::application::review::ReviewSetup>>,
    /// Transcript length at the last episode: the idle sweep asks each minute.
    pub(crate) episode_len: usize,
    pub(crate) review_handle: Option<tokio::task::JoinHandle<()>>,
    /// Transcript length already covered by a spawned review — reviews batch
    /// and see only messages past this mark (see `review.rs`).
    pub(crate) reviewed_len: Arc<AtomicUsize>,
    /// Highest transcript length already queued for review.
    pub(crate) review_scheduled_len: Arc<AtomicUsize>,
    /// One review job at a time, so a later one trims what is already committed.
    pub(crate) review_gate: Arc<tokio::sync::Mutex<()>>,
    /// Live UI sink for streamed text; when set, the turn streams.
    pub(crate) delta_sink: Option<DeltaSink>,
    /// What went out of an answer that is still being written.
    pub(crate) half_said: std::sync::Mutex<String>,
    /// Why this turn lost the provider's cache (`note_cache_reset`: highest wins).
    pub(crate) last_cache_reset: Option<&'static str>,
    /// Where the last turn's wall clock went (`last_turn_timings`).
    pub(crate) timings: TurnTimings,
    /// The same, stamped by the deacon before the turn (a provider swap).
    pub(crate) pending_cache_reset: Option<&'static str>,
    /// What code ran ahead of the next turn (see `prefetch`, `ahead`).
    pub(crate) prefetched: Vec<prefetch::Prefetched>,
    /// The next turn's answer, asked for early (`head_start`).
    pub(crate) ahead: head_start::Ahead,
    /// Request-local notes the deacon adds (`context_notes`).
    pub(crate) context_notes: ContextNotes,
    /// Steps done while the model still wrote the others (`early_steps`).
    pub(crate) ran_early: std::sync::Mutex<turn::early_steps::Ran>,
    /// Tools the Gatekeeper says this turn needs (`early_tools`).
    pub(crate) early_tools: EarlyTools,
    /// What a running turn asks (`between_steps`). `None` normally.
    pub(crate) provider_refresh: Option<ProviderRefresh>,
    pub(crate) step_gate: Option<StepGate>,
}

impl Agent {
    /// Starts a fresh session; the system prompt is persisted with it so
    /// resume can restore the exact bytes.
    pub fn new(
        provider: Arc<dyn ChatProvider>,
        catalog: Arc<ToolCatalog>,
        store: Arc<Store>,
        tool_context: ToolContext,
        system_prompt: impl Into<String>,
        config: AgentConfig,
    ) -> Result<Self, RegentError> {
        let session_id = SessionId::generate();
        let system_prompt = SystemPrompt::new(system_prompt);
        // Adopt the caller's interrupt if it handed one over, else mint one and
        // hand it down: a `delegate_task` child gets a clone of the parent's
        // context, so adopting here is what stops it with the parent.
        let cancel = tool_context.cancel_token().unwrap_or_default();
        let tool_context = tool_context.with_cancel(cancel.clone());
        store.create_session(
            &session_id,
            &config.source,
            Some(provider.model()),
            Some(&system_prompt),
            None,
        )?;
        Ok(Self {
            provider,
            catalog,
            store,
            tool_context,
            config,
            session_id,
            transcript: Transcript::new(),
            system_prompt,
            cancel,
            turn_api_calls: 0,
            spent: Default::default(),
            last_turn_budget_exhausted: false,
            compression_broken: false,
            last_request_input_tokens: None,
            last_turn_cache_read: None,
            last_turn_cache_write: None,
            graph: None,
            review: None,
            review_handle: None,
            episode_len: 0,
            reviewed_len: Arc::new(AtomicUsize::new(0)),
            review_scheduled_len: Arc::new(AtomicUsize::new(0)),
            review_gate: Arc::new(tokio::sync::Mutex::new(())),
            delta_sink: None,
            half_said: std::sync::Mutex::default(),
            last_cache_reset: None,
            timings: TurnTimings::default(),
            pending_cache_reset: None,
            prefetched: Vec::new(),
            ahead: head_start::Ahead::default(),
            context_notes: ContextNotes::default(),
            ran_early: std::sync::Mutex::default(),
            early_tools: EarlyTools::default(),
            provider_refresh: None,
            step_gate: None,
        })
    }

    /// The frozen system prompt exactly as every turn sends it. Stable-prefix
    /// telemetry hashes THIS — never a live store re-read, because mid-session
    /// persona edits don't reach the wire until the next session build.
    #[must_use]
    pub fn system_prompt(&self) -> &str {
        &self.system_prompt
    }

    /// The tool definitions exactly as `run_turn` derives them each turn —
    /// re-derived per call so telemetry can catch serialization instability.
    #[must_use]
    pub fn tool_definitions(&self) -> Vec<regent_kernel::ToolDefinition> {
        self.catalog.definitions()
    }

    /// Attaches graph memory (episode capture on compression splits).
    #[must_use]
    pub fn with_graph_memory(mut self, graph: Arc<regent_graph::GraphMemory>) -> Self {
        self.graph = Some(graph);
        self
    }

    /// Attaches a delta sink; turns then stream assistant text to it as the
    /// model produces it (the deacon forwards these as `message.delta`).
    #[must_use]
    pub fn with_delta_sink(mut self, sink: DeltaSink) -> Self {
        self.delta_sink = Some(sink);
        self
    }

    /// Repoints this session's tools at a different tree: the *only* legal way
    /// to move a live session's workspace. What was read so far still counts.
    /// The caller must build `ctx` through the same constructor used at session
    /// birth, so the jail is **recomputed**, never edited: opening a real repo
    /// is what turns the jail on (`should_sandbox`'s `workspace_set` trigger),
    /// and a setter that mutated a root in place would keep an unjailed context
    /// pointed at the user's actual project.
    pub fn set_tool_context(&mut self, ctx: ToolContext) {
        self.tool_context = ctx.continuing(&self.tool_context);
    }

    #[must_use]
    pub fn session_id(&self) -> &SessionId {
        &self.session_id
    }

    /// Handle for interrupting a running turn from another task (Ctrl-C,
    /// `/stop`, shutdown). An abandoned model call never enters history.
    #[must_use]
    pub fn cancel_handle(&self) -> CancellationToken {
        self.cancel.clone()
    }

    /// Re-arms the interrupt after a cancelled turn — a cancelled token
    /// stays cancelled, so long-lived sessions (gateway) reset per turn.
    ///
    /// The context is re-stamped with the new token, or children spawned after
    /// a reset would adopt the *cancelled* one and stop immediately.
    pub fn reset_interrupt(&mut self) {
        self.cancel = CancellationToken::new();
        self.tool_context = self.tool_context.clone().with_cancel(self.cancel.clone());
    }

    /// Swaps the provider (a model/key/config change). Costs the cached prefix.
    pub fn set_provider(&mut self, provider: Arc<dyn ChatProvider>) {
        self.provider = provider;
    }

    /// ADR-038 P2: one-way light→full profile escalation. Swaps in the FULL
    /// catalog + prompt the deacon rebuilt and stamps the coming turn's
    /// `cache_reset: "profile"`. Alongside the compression session-split,
    /// this is the only sanctioned mid-session prompt change — it happens at
    /// most once per session and only ever upward (light→full), so it can't
    /// oscillate the cache.
    pub fn escalate_profile(&mut self, catalog: Arc<ToolCatalog>, system_prompt: String) {
        self.catalog = catalog;
        self.system_prompt = SystemPrompt::new(system_prompt);
        self.pending_cache_reset = Some("profile");
    }
}
