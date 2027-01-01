//! Per-session Agent lifecycle, one turn at a time. Each sibling is one concern.
mod about_graph;
mod admin;
mod answers;
mod aside;
mod backfill;
mod board_queries;
mod branch;
mod build;
mod cards;
mod catalogs;
mod closing;
mod code;
mod code_checks;
mod compact;
mod connectors;
mod context;
mod drawing_line;
mod entry;
mod explore;
mod goal;
mod guest;
mod head_start;
mod hooks;
mod instant;
mod job_check;
mod job_hook;
mod library;
mod lifecycle;
mod limits;
mod live_route;
mod live_turn;
mod memory_queries;
mod outside;
mod own_cards;
mod prefetch;
mod profile_estimate;
mod prompt_lines;
mod queries;
mod rewind;
mod run;
mod said;
mod sandbox;
mod scheduled;
mod session_ctx;
mod side_models;
mod superpowers;
mod telemetry;
mod titling;
mod turn_files;
mod turn_meta;
mod turn_setup;
mod workspace_rebind;
pub use admin::AdminDeps;
pub use code::{CodeRun, CodeStartResult};
pub use compact::Compacted;
pub use goal::GOAL_TURNS;
pub(crate) use hooks::{code_detail, is_error, summarize};
pub use limits::agent_template_from;
pub use rewind::Rewind;
pub use scheduled::ScheduledJobs;
pub(crate) use titling::{exchange_snippet, opening_title};
pub use turn_setup::TurnFacts;
pub use {backfill::BackfillReport, branch::Branch};
pub(crate) use {job_check::Checked, job_hook::describe};

use crate::domain::contracts::{OutboundTx, PlatformDelivery, ProviderFactory};
use hooks::SessionEntry;
use regent_agent::AgentConfig;
use regent_kernel::SessionId;
use regent_skills::SkillLibrary;
use regent_store::Store;
use session_ctx::Asking;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, Weak};
use tokio::sync::Mutex;

/// Seconds since the epoch, for the idle-review sweep (its threshold is minutes).
pub(super) fn now_epoch() -> u64 {
    regent_store::now_epoch() as u64
}

/// How long a session must sit untouched before its tail is learned from: a
/// pause mid-conversation isn't the end, walking away is.
pub(super) const IDLE_REVIEW_AFTER_SECS: u64 = 10 * 60;

pub struct SessionManager {
    /// Builds a provider for a model id; new sessions use the current model.
    provider_factory: ProviderFactory,
    /// Active model for new sessions (`set_model`); shared with `live_route`.
    current_model: Arc<std::sync::Mutex<String>>,
    own_model: std::sync::atomic::AtomicBool,
    /// Bumped on every model/key/config change; a session whose stamp lags is
    /// rebuilt at turn start and before every model call (`live_route`).
    routing_epoch: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) connector_home: OnceLock<PathBuf>,
    config_follow: OnceLock<live_route::ConfigFollow>,
    /// A pinned clock for the session start line (`install_clock`).
    clock: OnceLock<prompt_lines::Clock>,
    store: Arc<Store>,
    graph: Arc<regent_graph::GraphMemory>,
    skills: Arc<SkillLibrary>,
    cwd: PathBuf,
    /// Template cloned per session (source overridden to "deacon"); built from
    /// config.yaml at the composition root — the single behavior source.
    agent_template: std::sync::RwLock<AgentConfig>,
    /// The tools that are switched off (config `tools.disabled`), in every chat.
    switches: regent_tools::Switches,
    /// Withheld until `load_tools` activates them (config `tools.deferred`).
    deferred_tools: Vec<String>,
    /// Adaptive tiering (SPL §3.5): auto-defer tools used in too small a share
    /// of the last 30 days' turns (config `tools.auto_tier`, `…_min_share`).
    auto_tier: bool,
    auto_tier_min_share: f64,
    pinned_tools: Vec<String>, // never auto-deferred (`tools.pinned`, §3.5)
    /// ADR-038 P1: route plain chat sessions to the `light` profile
    /// (config `tools.light_profile`; the kill-switch).
    light_profile: bool,
    /// Gap S7 lifecycle hooks (config `tools.hook_tool_start` /
    /// `tools.hook_tool_complete`); `None` when neither is set.
    shell_hook: Option<Arc<regent_tools::ShellHook>>,
    /// What the owner is asked about: live, so a toggle reaches OPEN sessions.
    asking: Arc<Asking>,
    /// The client draws question cards (`capabilities: ["questions"]` on
    /// `session.create`); otherwise questions go out as numbered text.
    client_supports_questions: Arc<std::sync::atomic::AtomicBool>,
    /// See `ends_with_the_answer`.
    one_answer: std::sync::atomic::AtomicBool,
    entries: Mutex<HashMap<SessionId, SessionEntry>>,
    live_turns: Arc<live_turn::LiveTurns>,
    out_tx: OutboundTx,
    /// How chats from outside are answered; empty: only the client is told.
    platform_delivery: OnceLock<Arc<dyn PlatformDelivery>>,
    /// The chat apps' own model (`gateway.model`); `None`: the current one.
    gateway_model: live_route::OwnModel,
    side_models: side_models::SideModels,
    /// Self-handle for the `regent` admin tool's dispatcher (`install_admin`).
    self_ref: OnceLock<Weak<SessionManager>>,
    /// Cron/config/speech the admin dispatcher needs. Set by `install_admin`.
    admin: OnceLock<AdminDeps>,
    /// Rung when a card should be started now (`board_dispatch`).
    board_bell: Arc<tokio::sync::Notify>,
    /// The cards somebody started or sent back through this very engine.
    started_here: std::sync::Mutex<std::collections::HashSet<String>>,
    own_cards: own_cards::OwnCards,
    /// The question each session waits on right now.
    cards_up: hooks::CardsUp,
    /// Durable record of every job that outlives the turn that started it (W1):
    /// it survives the session that filed it and the process that ran it.
    jobs: Arc<regent_jobs::JobLedger>,
    /// How many detached jobs may RUN at once. Shared like the ledger: each
    /// session has its own `BackgroundTaskTool`, the cap is the process's.
    job_slots: Arc<tokio::sync::Semaphore>,
    jobs_dir: OnceLock<PathBuf>, // job undo pre-images; see `job_files.rs`
    /// Part H: where sessions' commands run (`install_sandbox`).
    sandbox: OnceLock<Arc<regent_tools::SandboxHost>>,
}

impl SessionManager {
    // Composition-root wiring — all dependencies arrive explicitly.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        provider_factory: ProviderFactory,
        initial_model: impl Into<String>,
        store: Arc<Store>,
        graph: Arc<regent_graph::GraphMemory>,
        skills: Arc<SkillLibrary>,
        cwd: PathBuf,
        agent_template: AgentConfig,
        tools_cfg: crate::domain::config::ToolsConfig,
        out_tx: OutboundTx,
    ) -> Self {
        // Boot recovery runs here, once, before any session exists: a job the
        // previous process left running is marked `interrupted` so it is
        // delivered as news instead of disappearing (W1).
        let jobs = Arc::new(regent_jobs::JobLedger::new(Arc::clone(&store)));
        jobs.recover();
        Self {
            provider_factory,
            current_model: Arc::new(std::sync::Mutex::new(initial_model.into())),
            own_model: Default::default(),
            routing_epoch: Arc::default(),
            config_follow: OnceLock::new(),
            connector_home: OnceLock::new(),
            clock: OnceLock::new(),
            store,
            graph,
            skills,
            cwd,
            agent_template: agent_template.into(),
            switches: regent_tools::Switches::new(tools_cfg.disabled),
            deferred_tools: tools_cfg.deferred,
            auto_tier: tools_cfg.auto_tier,
            auto_tier_min_share: tools_cfg.auto_tier_min_share,
            pinned_tools: tools_cfg.pinned,
            light_profile: tools_cfg.light_profile,
            shell_hook: {
                let hook = regent_tools::ShellHook::new(
                    &tools_cfg.hook_tool_start,
                    &tools_cfg.hook_tool_complete,
                );
                hook.is_active().then(|| Arc::new(hook))
            },
            asking: Arc::new(Asking::new(
                tools_cfg.auto_approve,
                tools_cfg.ask_before_final,
            )),
            one_answer: std::sync::atomic::AtomicBool::new(false),
            client_supports_questions: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            entries: Mutex::new(HashMap::new()),
            live_turns: Arc::default(),
            out_tx,
            platform_delivery: OnceLock::new(),
            gateway_model: Arc::default(),
            side_models: Arc::default(),
            self_ref: OnceLock::new(),
            admin: OnceLock::new(),
            board_bell: Arc::default(),
            started_here: std::sync::Mutex::default(),
            own_cards: Arc::default(),
            cards_up: Arc::default(),
            jobs,
            job_slots: Arc::new(tokio::sync::Semaphore::new(
                crate::application::background_task_tool::MAX_CONCURRENT_JOBS,
            )),
            jobs_dir: OnceLock::new(),
            sandbox: OnceLock::new(),
        }
    }

    /// The durable job ledger (W1) — shared with the `background_task` tool and
    /// the turn paths that relay finished work.
    #[must_use]
    pub fn jobs(&self) -> Arc<regent_jobs::JobLedger> {
        Arc::clone(&self.jobs)
    }

    /// The process-wide pool of background-job slots.
    #[must_use]
    pub fn job_slots(&self) -> Arc<tokio::sync::Semaphore> {
        Arc::clone(&self.job_slots)
    }

    /// The memory graph, for the turn path's shadow measurement (W3).
    #[must_use]
    pub fn graph(&self) -> &Arc<regent_graph::GraphMemory> {
        &self.graph
    }
}
