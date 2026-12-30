//! Runtime knobs: context compaction, memory, cron, autonomous board, the HTTP
//! ingress, and tool exposure. Every section defaults so a minimal config.yaml
//! still boots; `deny_unknown_fields` makes a typo a hard error, not a silent
//! default.

use serde::{Deserialize, Serialize};

/// How the chat looks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChatConfig {
    /// Show the model's thinking while it works, folded.
    pub show_thinking: bool,
    /// What a message does that is sent while Regent works. Not set, each app
    /// goes on as it did: the App interrupts, the terminal waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub while_busy: Option<WhileBusy>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhileBusy {
    /// It stops him, and he takes it instead.
    Interrupt,
    /// It waits until he is done.
    Queue,
}

impl Default for ChatConfig {
    fn default() -> Self {
        Self {
            show_thinking: true,
            while_busy: None,
        }
    }
}

impl ChatConfig {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ContextConfig {
    pub max_tokens: u32,
    /// f64 (not f32): must round-trip config.get/config.set JSON exactly —
    /// an f32 0.85 reads back as 0.85000002… in the settings UI.
    pub trigger_fraction: f64,
    pub protect_last_n: usize,
    /// SPL P3 (§3.8): once a tool result is this many user turns old, its content
    /// is replaced by a stub, shrinking history and deferring compaction. Batched
    /// behind a token floor; `protect_last_n` is honored absolutely.
    pub prune_after_turns: usize,
    /// Per-model context-window overrides (ADR-038 P0a): exact model id →
    /// window in tokens. Wins over the built-in family table, which only knows
    /// documented cloud families and goes stale as providers grow their
    /// windows — this is how a user keeps up without a release, and the ONLY
    /// way to size a local model (an Ollama window is a server setting, not a
    /// model-family fact). Too LOW merely compacts early; too HIGH overflows
    /// requests — when unsure, undershoot. Empty (default) = table + fallback.
    pub windows: std::collections::HashMap<String, u32>,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            max_tokens: 200_000,
            trigger_fraction: 0.85,
            protect_last_n: 10,
            prune_after_turns: 5,
            windows: std::collections::HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MemoryConfig {
    /// Base directory for skills, cron jobs, and state.db.
    /// Tilde is expanded at runtime.
    pub home: String,
    /// Enable the local ONNX semantic (vector) lane of memory retrieval.
    /// When true (default) the deacon loads the embedding model on boot and
    /// fuses vector recall with FTS + graph; if the model can't load, memory
    /// degrades to FTS + graph rather than failing.
    pub embeddings: bool,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            home: "~/.regent".to_owned(),
            embeddings: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CronConfig {
    pub tick_interval_secs: u64,
}

impl Default for CronConfig {
    fn default() -> Self {
        Self {
            tick_interval_secs: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BoardConfig {
    /// Opt-in: when true, the deacon auto-runs `todo` tasks on the default
    /// board through an agent. **Off by default** — autonomous execution (and
    /// its token spend) is never enabled silently. Boards still default to
    /// `human` review, so even when enabled nothing self-completes unless a
    /// board's policy says so.
    pub enabled: bool,
    /// Seconds between dispatch ticks.
    pub tick_interval_secs: u64,
    /// Most tasks dispatched per tick (so one busy board can't starve the loop).
    pub max_per_tick: usize,
}

impl Default for BoardConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            tick_interval_secs: 15,
            max_per_tick: 4,
        }
    }
}

/// Several agents on one request (`regent_agent::Swarm`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SwarmConfig {
    /// Regent shares out every bigger request, not only one at Ultra.
    pub enabled: bool,
    /// How many agents work at the same time; Ultra goes by it too.
    pub agents: usize,
}

impl Default for SwarmConfig {
    fn default() -> Self {
        let regent_agent::Swarm { on, agents } = regent_agent::Swarm::default();
        Self {
            enabled: on,
            agents,
        }
    }
}

impl SwarmConfig {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// One agent is no swarm, and too many only wait for the provider.
    pub fn validate(&self) -> Result<(), String> {
        let most = regent_agent::MOST_AGENTS;
        match self.agents {
            n if (2..=most).contains(&n) => Ok(()),
            n => Err(format!(
                "swarm.agents: {n} must be a number from 2 to {most}"
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HttpConfig {
    /// Opt-in REST ingress (`/health` + bearer-auth `/v1/chat`). **Off by
    /// default** — the deacon's primary transport is stdio JSON-RPC.
    pub enabled: bool,
    /// Listen address. Defaults to loopback so it is never world-exposed by
    /// accident; bind to `0.0.0.0:..` deliberately to face the network.
    pub bind: String,
    /// Bearer token required on `/v1/chat`. Empty disables the listener
    /// (deny-by-default — never serve the REST surface unauthenticated).
    pub token: String,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bind: "127.0.0.1:7878".to_owned(),
            token: String::new(),
        }
    }
}

#[path = "tools.rs"]
mod tools;
pub use tools::ToolsConfig;
