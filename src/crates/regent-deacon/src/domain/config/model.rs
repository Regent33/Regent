//! Model + provider config: the main model, the multi-provider map, per-agent
//! defaults, MoM groups, and spend limits. `ProviderKind` itself (the wire
//! enum) lives in `config::provider_kind` — adding a provider touches only that.

use super::provider_kind::ProviderKind;
use regent_kernel::ModelRef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModelConfig {
    pub default: String,
    pub effort: regent_providers::Effort,
    /// Fast mode: the provider's quicker queue, at a higher price. Not written
    /// while off, for the same reason as `thinking`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fast: bool,
    /// Off = ask the model not to think, or for the least where it always does.
    /// `effort` is kept for when it is on again. Not written while on: older
    /// builds refuse unknown keys.
    #[serde(skip_serializing_if = "Clone::clone")]
    pub thinking: bool,
    /// Wire protocol: "anthropic" (native Messages API, prompt-cache
    /// breakpoints) or "openai" (any OpenAI-compatible endpoint).
    pub provider: ProviderKind,
    /// Overrides the provider base URL (None = provider's own default).
    pub base_url: Option<String>,
    /// Model for the background-review learning loop (same `provider/model`
    /// syntax as chat refs, resolved through the same routing). `None` =
    /// the reviewer inherits each session's chat model — fine on a strong
    /// model, but a weak chat model then grades its own sessions and
    /// reliably concludes "Nothing to save". Point this at your strongest
    /// configured model to make learning quality independent of chat cost.
    pub review: Option<String>,
    /// Model that shortens a chat which got too long for its own model; it is
    /// sent the whole beginning. `None`: the chat's own. Not written while
    /// unset, as `fast`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Model for the agents Regent starts from a chat. Saved agents have their
    /// own. `None`: the chat's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents: Option<String>,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            default: "claude-sonnet-5-6".to_owned(),
            provider: ProviderKind::default(),
            base_url: None,
            review: None,
            summary: None,
            agents: None,
            effort: regent_providers::Effort::default(),
            thinking: true,
            fast: false,
        }
    }
}

/// One configured provider: a wire protocol (`kind`), an optional endpoint
/// override, the env var holding its key, and the model ids it serves. One
/// `api_key_env` serves every model in `models` (multi-model-per-key — §3).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct ProviderSpec {
    pub kind: ProviderKind,
    /// Override the wire base URL; `None` = the kind's own default.
    pub base_url: Option<String>,
    /// Env var name holding the API key (read at registry build — never the
    /// key itself, so secrets stay out of config and version control).
    pub api_key_env: String,
    /// Model ids this provider serves — the catalog `model.list` merges in.
    pub models: Vec<String>,
}

/// Per-agent model defaults: the primary model and an ordered fallback chain
/// applied to every named-agent provider built through the registry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct AgentsDefaults {
    pub primary: Option<ModelRef>,
    pub fallbacks: Vec<ModelRef>,
    /// With no explicit `fallbacks`, try the user's other configured models
    /// when the main one fails. On by default. Off skips ONLY that automatic
    /// list: explicit `fallbacks` are written down by the user and still apply.
    pub auto_fallback: bool,
}

impl Default for AgentsDefaults {
    fn default() -> Self {
        Self {
            primary: None,
            fallbacks: Vec::new(),
            auto_fallback: true,
        }
    }
}

impl AgentsDefaults {
    /// Semantic check serde can't express: a ref's `key_slot` must name a real
    /// stored-slot number (1..=[`MAX_KEY_SLOTS`](super::MAX_KEY_SLOTS)).
    /// Enforced on the validated `config.set` path so a bad slot is rejected
    /// at write time; hand-edited files degrade at resolve time instead
    /// (that link reports MissingKey and the chain falls through).
    pub fn validate(&self) -> Result<(), String> {
        let max = super::MAX_KEY_SLOTS as u8;
        for r in self.primary.iter().chain(&self.fallbacks) {
            if let Some(n) = r.key_slot
                && !(1..=max).contains(&n)
            {
                return Err(format!(
                    "agents_defaults: {}/{} key_slot {n} is out of range (1..={max})",
                    r.provider, r.model
                ));
            }
        }
        Ok(())
    }
}

/// One Mixture-of-Models group (§B): proposer model specs answered in parallel,
/// then `aggregator` synthesizes them. Specs are `"provider/model"` (or a bare
/// id resolved against `agents_defaults.primary`) — resolved through the
/// provider registry at run time. `max_proposers` 0 = the runner default (3).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct MomGroupConfig {
    pub proposers: Vec<String>,
    pub aggregator: String,
    pub max_proposers: usize,
}

/// Spend limits (W2.4): for one message, and for a day.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LimitsConfig {
    /// Per-turn spend ceiling in total tokens (prompt + completion, summed over
    /// the turn's model calls). Absent/`null` (default) = no ceiling. Bounds the
    /// cost of a single message; maps to `AgentConfig::max_turn_tokens`.
    pub max_turn_tokens: Option<u32>,
    /// What everything Regent does in a day may cost, in dollars. Absent/`null`
    /// (default) = no limit. Only what a provider tells the price of counts, as
    /// OpenRouter does.
    pub dollars_a_day: Option<f64>,
}

/// The constitutional values layer (character + hard boundaries, shipped in
/// `regent-kernel`). **Always on and not disableable**: nothing reads this
/// field. It is kept so a config file that has it still loads.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConstitutionConfig {
    pub enabled: bool,
}

impl Default for ConstitutionConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_slot_bounds_are_enforced() {
        let mut ad = AgentsDefaults {
            primary: Some(ModelRef::new("a", "m").with_key_slot(1)),
            fallbacks: vec![ModelRef::new("a", "m").with_key_slot(8)],
            ..AgentsDefaults::default()
        };
        assert!(ad.validate().is_ok(), "1 and MAX are valid slots");
        ad.fallbacks.push(ModelRef::new("a", "m").with_key_slot(9));
        let err = ad.validate().unwrap_err();
        assert!(err.contains("key_slot 9"), "names the bad slot: {err}");
        ad.fallbacks.pop();
        ad.primary = Some(ModelRef::new("a", "m").with_key_slot(0));
        assert!(ad.validate().is_err(), "0 is not a slot");
    }
}
