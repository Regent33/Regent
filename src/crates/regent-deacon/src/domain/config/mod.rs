//! Deacon configuration schema (root). All fields have defaults so a minimal
//! (or missing) config.yaml always produces a working config; unknown keys are
//! a hard error so a typo never silently falls back to a default. The sections
//! live in the sibling modules and are re-exported here.

mod gatekeeper;
mod gatekeeper_decisions;
mod gatekeeper_hosts;
mod gateway;
mod model;
mod model_lists;
mod model_lists_hosted;
mod model_lists_plans;
mod owner_only;
mod provider_catalog;
mod provider_kind;
mod runtime;
mod side_models;
mod speech;
mod starter;

pub use gatekeeper::{
    GatekeeperBackend, GatekeeperConfig, GatekeeperDecisions, SuperpowersDecision,
    TurnSetupDecision, default_backend, model_options,
};
pub use gateway::GatewayConfig;
pub use model::{
    AgentsDefaults, ConstitutionConfig, LimitsConfig, ModelConfig, MomGroupConfig, ProviderSpec,
};
pub use model_lists::ProviderModels;
pub use owner_only::owner_only_changes;
pub use provider_catalog::OLLAMA_CLOUD_MODELS;
pub use provider_kind::{MAX_KEY_SLOTS, ProviderKind};
pub use regent_tools::infra::connectors::Settings as ConnectorSettings;
pub use regent_tools::infra::generation::GenerationConfig;
pub use runtime::{
    BoardConfig, ChatConfig, ContextConfig, CronConfig, HttpConfig, MemoryConfig, SwarmConfig,
    ToolsConfig, WhileBusy,
};
pub use speech::{AsrConfig, CallConfig, SpeechConfig, TtsConfig, VisionConfig, WeightFile};
pub use starter::starter;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// v3: the `gatekeeper:` section (additive; nothing to migrate).
pub const CURRENT_CONFIG_VERSION: u32 = 3;

/// Full deacon configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DeaconConfig {
    /// Bumped when the schema changes. Missing keys are filled with defaults
    /// (additive reconcile — same pattern as store schema versions).
    #[serde(rename = "_config_version")]
    pub config_version: u32,
    pub model: ModelConfig,
    /// Not written while untouched, for the same reason as `gatekeeper`.
    #[serde(skip_serializing_if = "ChatConfig::is_default")]
    pub chat: ChatConfig,
    pub context: ContextConfig,
    /// Spend/rate limits (W2.4) — currently a per-turn token ceiling.
    pub limits: LimitsConfig,
    pub memory: MemoryConfig,
    pub cron: CronConfig,
    pub board: BoardConfig,
    /// Several agents on one request. Not written while untouched, as `gatekeeper`.
    #[serde(skip_serializing_if = "SwarmConfig::is_default")]
    pub swarm: SwarmConfig,
    pub http: HttpConfig,
    pub tools: ToolsConfig,
    pub speech: SpeechConfig,
    /// Named providers usable simultaneously (multi-provider; each keyed
    /// independently). Empty = today's single-provider behavior (the `model`
    /// section + env). A named-agent `model` of `"<provider>/<id>"` resolves
    /// through this map; a bare id falls back to `agents_defaults.primary`.
    pub providers: HashMap<String, ProviderSpec>,
    /// Per-agent model defaults applied when a named agent runs through the
    /// provider registry (primary + an ordered fallback chain).
    pub agents_defaults: AgentsDefaults,
    /// The chat apps' own model. Not written while untouched, as `gatekeeper`.
    #[serde(skip_serializing_if = "GatewayConfig::is_default")]
    pub gateway: GatewayConfig,
    /// Named Mixture-of-Models groups (§B): name → proposers + an aggregator.
    pub mom: HashMap<String, MomGroupConfig>,
    pub constitution: ConstitutionConfig,
    /// The Gatekeeper layer (ADR-047): off by default, owner-only. Not written
    /// while untouched, so a config from this build still loads on one without
    /// it (older builds refuse unknown keys).
    #[serde(skip_serializing_if = "GatekeeperConfig::is_default")]
    pub gatekeeper: GatekeeperConfig,
    /// Part H: where commands run (on by default, owner-only). Not written
    /// while untouched, for the same reason as `gatekeeper`.
    #[serde(skip_serializing_if = "sandbox_is_default")]
    pub sandbox: regent_sandbox::Policy,
    #[serde(skip_serializing_if = "ConnectorSettings::is_empty")]
    pub mcp: ConnectorSettings,
    /// Who makes pictures and clips, and with which model. Unset, Regent asks.
    #[serde(skip_serializing_if = "GenerationConfig::is_unset")]
    pub generation: GenerationConfig,
}

fn sandbox_is_default(policy: &regent_sandbox::Policy) -> bool {
    *policy == regent_sandbox::Policy::default()
}

impl Default for DeaconConfig {
    fn default() -> Self {
        Self {
            config_version: CURRENT_CONFIG_VERSION,
            model: ModelConfig::default(),
            chat: ChatConfig::default(),
            context: ContextConfig::default(),
            limits: LimitsConfig::default(),
            memory: MemoryConfig::default(),
            cron: CronConfig::default(),
            board: BoardConfig::default(),
            swarm: SwarmConfig::default(),
            http: HttpConfig::default(),
            tools: ToolsConfig::default(),
            speech: SpeechConfig::default(),
            providers: HashMap::new(),
            agents_defaults: AgentsDefaults::default(),
            gateway: GatewayConfig::default(),
            mom: HashMap::new(),
            constitution: ConstitutionConfig::default(),
            gatekeeper: GatekeeperConfig::default(),
            sandbox: regent_sandbox::Policy::default(),
            mcp: ConnectorSettings::default(),
            generation: GenerationConfig::default(),
        }
    }
}

#[cfg(test)]
#[path = "tests/sandbox.rs"]
mod sandbox_tests;

#[cfg(test)]
#[path = "tests/thinking.rs"]
mod thinking_tests;

#[cfg(test)]
#[path = "tests/swarm.rs"]
mod swarm_tests;

#[cfg(test)]
#[path = "tests/defaults.rs"]
mod tests;
