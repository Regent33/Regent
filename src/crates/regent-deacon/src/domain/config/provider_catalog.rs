//! Curated default model catalogs per provider KIND — the pickable list a
//! provider offers when its config `models:` is empty. This is a UI/discovery
//! convenience only: it is NEVER written back into config.yaml (the
//! `providers.models` op reads it live; `config.set` only ever persists the
//! dotted path it's handed). A user's own `models:` list always wins.
//!
//! OpenRouter slugs were verified against openrouter.ai/api/v1/models and the
//! per-org catalog pages on 2026-07-10; native-API ids come from each
//! provider's own conventions (`-latest` aliases where the provider offers
//! them). When an id is uncertain it's left out: an empty list falls back to
//! the free-text entry in the UI, which beats a stale id that 404s. `Ollama`
//! is empty on purpose — its catalog is whatever the user has pulled locally,
//! which only the machine knows. One static table > splitting; the file runs
//! past 200 lines because OpenRouter alone carries ~46 entries.

use super::model::ProviderSpec;
use super::model_lists::ProviderModels;
use super::provider_kind::ProviderKind;

/// Ollama's HOSTED catalog (ollama.com) — distinct from the local kind default
/// (empty: only the machine knows its pulls). Checked 2026-12-30 against
/// ollama.com's live /api/tags; models it no longer serves were dropped. Applied when an `ollama`-kind
/// provider's base_url points at ollama.com.
pub const OLLAMA_CLOUD_MODELS: &[&str] = &[
    "glm-5.4",
    "kimi-k3.1-pro",
    "deepseek-v4.1-flash",
    "deepseek-v4.1-flash:1214",
    "deepseek-v4.1-flash:1017",
    "mistral-large-4",
    "minimax-m3.1-flash",
    "mimo-v2.6-pro",
    "mimo-v2.6-flash",
    "muse-spark-open",
    "hy4",
    "inkling-2-small",
    "ergo",
    "glm-5.3",
    "glm-5.3-flash",
    "glm-5.2",
    "kimi-k3",
    "kimi-k2.7-code",
    "kimi-k2.6",
    "minimax-m3",
    "deepseek-v4-pro:0813",
    "nemotron-3.5-super",
    "nemotron-3-ultra",
    "nemotron-3-super",
    "gemma4:31b",
    "gpt-oss:120b",
    "gpt-oss:20b",
];

/// The same hosted models as runnable through a LOCAL daemon: ollama serves
/// cloud models via the `:cloud` tag (signed-in, no pull needed) — LOCAL-only
/// ids, never valid against ollama.com itself. Pre-listed so a local provider
/// with nothing pulled still offers a pickable catalog (live pulled tags lead
/// the list; "Custom…"/free-text always remains for anything else).
pub const OLLAMA_LOCAL_CLOUD_TAGS: &[&str] = &[
    "glm-5.4:cloud",
    "kimi-k3.1-pro:cloud",
    "deepseek-v4.1-flash:cloud",
    "mistral-large-4:cloud",
    "minimax-m3.1-flash:cloud",
    "mimo-v2.6-pro:cloud",
    "muse-spark-open:cloud",
    "glm-5.3:cloud",
    "glm-5.3-flash:cloud",
    "kimi-k3:cloud",
    "glm-5.2:cloud",
    "kimi-k2.7-code:cloud",
    "kimi-k2.6:cloud",
    "minimax-m3:cloud",
    "deepseek-v4-pro:0813-cloud",
    "gemma4:31b-cloud",
    "gpt-oss:120b-cloud",
    "gpt-oss:20b-cloud",
];

impl ProviderSpec {
    /// The curated defaults this provider's KIND contributes to its pickable
    /// catalog: an `ollama`-kind provider pointed at ollama.com gets the HOSTED
    /// list; every other kind gets its own `default_models`.
    #[must_use]
    pub fn curated_defaults(&self) -> &'static [&'static str] {
        if self.kind == ProviderKind::Ollama
            && self
                .base_url
                .as_deref()
                .is_some_and(|u| u.contains("ollama.com"))
        {
            OLLAMA_CLOUD_MODELS
        } else {
            self.kind.default_models()
        }
    }

    /// Whether any catalog already offers `model` — the provider's own
    /// configured `models:` list or its kind's curated defaults. A model a
    /// user applies that neither offers is a CUSTOM id.
    #[must_use]
    pub fn offers(&self, model: &str) -> bool {
        self.models.iter().any(|m| m == model) || self.curated_defaults().contains(&model)
    }

    /// The id `<name>/<rest>` names on this provider, called `name`: the whole
    /// spelling when any catalog offers it (NVIDIA serves `nvidia/nemotron-…`
    /// whole, and the App shows it under that same label), else `rest`. The
    /// one tie rule the config writer and the router share (critic I1).
    #[must_use]
    pub fn id_for(&self, name: &str, rest: &str) -> String {
        let whole = format!("{name}/{rest}");
        if self.offers(&whole) {
            whole
        } else {
            rest.to_owned()
        }
    }
}

#[cfg(test)]
#[path = "provider_catalog_tests.rs"]
mod tests;
