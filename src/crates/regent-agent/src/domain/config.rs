#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// Hard ceiling on model calls per turn (the default).
    pub max_iterations: u32,
    /// Session source tag persisted to the store (`cli`, `gateway`, …).
    pub source: String,
    /// Fallback context window (tokens) for compression preflight and the
    /// context meter. The provider's own known window wins when the active
    /// model's family is recognized (`ChatProvider::context_window`, ADR-038
    /// P0a); this value is used only for models whose window is unknown.
    pub max_context_tokens: u32,
    /// Per-model overrides (deacon `context.windows`): exact model id →
    /// window in tokens. Checked FIRST — before the provider's family table —
    /// so users can track provider window bumps and size local models without
    /// a release. Keyed on the ACTIVE model each read, so it stays
    /// failover-aware. Empty (default) = no overrides.
    pub context_windows: std::collections::HashMap<String, u32>,
    pub compression: CompressionConfig,
    /// Writes the summary that takes the place of a long chat's beginning.
    pub summary_model: super::side_model::SideModel,
    /// Shared by sessions using this profile so a setting change reaches open chats.
    pub effort: std::sync::Arc<std::sync::RwLock<regent_providers::Effort>>,
    /// Somebody is waiting on a call: where `effort` is left to the model, it
    /// is asked for a quick answer (GPT-6 Luna: 1.8 s to the first word, not
    /// 3.0, with the same tools picked; measured 2026-12-26).
    pub quick: bool,
    /// Shared like `effort`: Fast mode, the provider's quicker queue.
    pub fast: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Shared like `effort`: how many agents work at once, and whether to look
    /// for work for them.
    pub swarm: std::sync::Arc<std::sync::RwLock<super::swarm::Swarm>>,
    /// This is a chat with the owner, so an Ultra or a swarm turn may plan,
    /// start agents and check its work. False (default) for a voice call, a
    /// guest, an agent or any side call: there Ultra is only the model's
    /// highest level, and a swarm is nothing.
    pub ultra: bool,
    /// Who sees the model think, while `show_thinking` is on. `None` (default):
    /// nobody.
    pub thinking_sink: Option<regent_providers::ThinkingSink>,
    /// Shared like `effort`, so the switch reaches open chats.
    pub show_thinking: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Extended-thinking budget in tokens. `Some(n)` makes the model reason
    /// before answering (passed through to providers that support it, with the
    /// thinking block replayed across tool-use turns); `None` (default) is off.
    pub thinking_budget: Option<u32>,
    /// Per-turn spend ceiling in total tokens (prompt + completion, summed
    /// across the turn's model calls). When the running total reaches this, the
    /// agent loop halts the turn (like `max_iterations`) instead of spending
    /// more. `None` (default) = no ceiling. Bounds the cost of a single message
    /// so a runaway or abusive turn can't run up unbounded API spend (W2.4).
    pub max_turn_tokens: Option<u32>,
    /// SPL P2 cadence gate (`docs/audits/2026-07-10-cadence-study.md`): the
    /// prompt-cache breakpoint policy for this session's SOURCE, resolved once
    /// at session build. `None` (default) = no explicit breakpoints. The deacon
    /// sets it from `cache_policy_for_source`; the turn loop applies it to the
    /// `ChatRequest`. Kept out of config.yaml on purpose — the study is the
    /// source of truth, so this is code-level policy for now.
    pub cache_policy: Option<regent_providers::CachePolicy>,
    /// Ceiling on a SINGLE completion, passed through as the request's
    /// `max_tokens`. `None` (default) lets the provider assume the model's own
    /// output maximum — right for a chat turn, which may legitimately need a
    /// long answer.
    ///
    /// Set it for internal turns whose output is short and bounded. Left unset,
    /// a metered provider pre-authorizes credit for the FULL ceiling and can
    /// refuse the call outright: OpenRouter answered every background review
    /// with `HTTP 402 … You requested up to 65536 tokens, but can only afford
    /// 31441`, which silently killed the entire learning loop (93 failures in
    /// one day on the reporting machine) on an account with plenty of credit
    /// for the ~1k tokens a review actually writes.
    pub max_output_tokens: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub enabled: bool,
    /// Compress when the estimated prompt exceeds this fraction of
    /// `max_context_tokens` (preflight default: 0.5). f64 so the value
    /// round-trips config JSON exactly (f32 0.85 reads back as 0.85000002…).
    pub trigger_fraction: f64,
    /// Newest messages kept verbatim through compression (default 20).
    pub protect_last_n: usize,
    /// SPL P3 tool-result pruning (§3.8): once a tool RESULT is this many user
    /// turns old, its content is replaced by a stub (`[result pruned — …]`),
    /// keeping the call/result structure valid. Batched behind a token floor so
    /// each prune pays for the cache reset it forces. Shrinks history so
    /// compaction fires later. `protect_last_n` is honored absolutely; user and
    /// assistant messages are never pruned. Default 5.
    pub prune_after_turns: usize,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_iterations: 90,
            source: "cli".to_owned(),
            max_context_tokens: 128_000,
            context_windows: std::collections::HashMap::new(),
            compression: CompressionConfig::default(),
            summary_model: Default::default(),
            thinking_budget: None,
            effort: Default::default(),
            quick: false,
            fast: Default::default(),
            swarm: Default::default(),
            ultra: false,
            thinking_sink: None,
            show_thinking: Default::default(),
            max_turn_tokens: None,
            cache_policy: None,
            max_output_tokens: None,
        }
    }
}

impl AgentConfig {
    /// Takes over how much a chat may hold and spend from `other`; everything
    /// else stays as it is.
    pub fn take_limits(&mut self, other: &Self) {
        self.max_context_tokens = other.max_context_tokens;
        self.context_windows.clone_from(&other.context_windows);
        self.max_turn_tokens = other.max_turn_tokens;
        self.compression = other.compression.clone();
    }
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            trigger_fraction: 0.5,
            protect_last_n: 20,
            prune_after_turns: 5,
        }
    }
}
