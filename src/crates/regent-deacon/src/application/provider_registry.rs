//! Provider registry: resolves a [`ModelRef`] (a configured provider name + a
//! model id) to a `ChatProvider`, each pair built once by
//! [`make_provider_factory`]; [`FallbackChat`] makes the per-agent chains.

use crate::application::key_slot;
use crate::application::provider_factory::make_provider_factory;
use crate::domain::config::ProviderSpec;
use regent_kernel::ModelRef;
use regent_providers::{ChatProvider, FallbackChat, FallbackHealth};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("unknown provider '{0}' (not in config.providers)")]
    UnknownProvider(String),
    #[error("provider '{provider}' has no API key (set ${env})")]
    MissingKey { provider: String, env: String },
    #[error("provider '{provider}' can't use its API key: {why}")]
    LockedKey { provider: String, why: String },
    #[error("fallback chain is empty")]
    EmptyChain,
}

/// Resolves `ModelRef`s to providers from the configured `providers` map.
/// Cheap to share (`Arc`); the build cache is internally synchronized.
pub struct ProviderRegistry {
    specs: HashMap<String, ProviderSpec>,
    cache: Mutex<HashMap<ModelRef, Arc<dyn ChatProvider>>>,
    health: Arc<FallbackHealth>,
}

impl ProviderRegistry {
    #[must_use]
    pub fn from_config(specs: &HashMap<String, ProviderSpec>) -> Self {
        Self {
            specs: specs.clone(),
            cache: Mutex::new(HashMap::new()),
            health: Arc::new(FallbackHealth::default()),
        }
    }

    /// `true` when at least one provider is configured (so callers can skip the
    /// registry path entirely under today's single-provider setup).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    /// Resolve (and memoize) a provider for a model. Typed errors, never panics.
    /// The key is read from the environment at resolve time (never stored).
    /// A ref pinned to a `key_slot` reads that slot's var (`<BASE>_<N>`, slot
    /// 1 = the base var), or once it was deleted another key of the same
    /// provider (`key_slot`). With none it is a `MissingKey`, so a chain skips
    /// the link.
    pub fn provider_for(&self, m: &ModelRef) -> Result<Arc<dyn ChatProvider>, RegistryError> {
        if let Some(hit) = self.cache.lock().unwrap().get(m) {
            return Ok(Arc::clone(hit));
        }
        let (spec, key) = self.spec_and_key(m)?;
        let factory = make_provider_factory(spec.kind, key, spec.base_url.clone());
        let provider = factory(&m.model);
        self.cache
            .lock()
            .unwrap()
            .insert(m.clone(), Arc::clone(&provider));
        Ok(provider)
    }

    /// The provider's spec and the key `m` reads from the environment (empty
    /// for a keyless provider). Only the kind's own `api_key_env` (or the slot
    /// `m` pins) is ever read: a key goes to its own provider's host and nowhere
    /// else (A5). Shared by `provider_for` and the chain report, so what the
    /// report calls "no key" is exactly what resolving would refuse.
    fn spec_and_key(&self, m: &ModelRef) -> Result<(&ProviderSpec, String), RegistryError> {
        let spec = self
            .specs
            .get(&m.provider)
            .ok_or_else(|| RegistryError::UnknownProvider(m.provider.clone()))?;
        // A provider with no `api_key_env` (e.g. local Ollama on localhost) is
        // KEYLESS: resolve to an empty key and skip the MissingKey gate. A
        // provider that DOES name a key var but has it unset is still MissingKey.
        if spec.api_key_env.is_empty() {
            return Ok((spec, String::new()));
        }
        let slot = key_slot::in_use(&spec.api_key_env, m.key_slot);
        let env_name = key_slot::var(&spec.api_key_env, slot);
        let key = std::env::var(&env_name).unwrap_or_default();
        // A server you run (LM Studio, local Ollama) is keyless while its named
        // var is unset; a slot pinned on purpose still means THAT key.
        if key.is_empty() && spec.kind.is_local() && m.key_slot.is_none_or(|n| n < 2) {
            return Ok((spec, key));
        }
        if key.is_empty() {
            let provider = m.provider.clone();
            return Err(match regent_kernel::key_lock::why_not_opened(&env_name) {
                Some(why) => RegistryError::LockedKey { provider, why },
                None => RegistryError::MissingKey {
                    provider,
                    env: env_name,
                },
            });
        }
        Ok((spec, key))
    }

    /// `m` with the slot whose key it uses: who pays, for the shared cooldown.
    fn with_its_key(&self, m: &ModelRef) -> ModelRef {
        let mut m = m.clone();
        if let Some(spec) = self.specs.get(&m.provider) {
            m.key_slot = key_slot::in_use(&spec.api_key_env, m.key_slot);
        }
        m
    }

    /// Build a fallback chain: `primary` first, then each fallback in
    /// order. Resolving the primary must succeed; an unresolvable fallback is
    /// skipped (logged) rather than failing the whole chain — a degraded chain
    /// still beats none.
    pub fn chain_for(
        &self,
        primary: &ModelRef,
        fallbacks: &[ModelRef],
        on_change: Option<regent_providers::ActiveChangeFn>,
    ) -> Result<Arc<dyn ChatProvider>, RegistryError> {
        let mut chain: Vec<Arc<dyn ChatProvider>> = vec![self.provider_for(primary)?];
        let mut routes = vec![self.with_its_key(primary)];
        for fb in fallbacks {
            match self.provider_for(fb) {
                Ok(p) => {
                    chain.push(p);
                    routes.push(self.with_its_key(fb));
                }
                Err(e) => tracing::warn!(fallback = %fb, %e, "skipping unresolvable fallback"),
            }
        }
        // Even a single route must observe the shared billing cooldown.
        let chat = FallbackChat::for_models(chain, &routes, Arc::clone(&self.health))
            .map_err(|_| RegistryError::EmptyChain)?;
        let chat = match on_change {
            Some(cb) => chat.with_on_change(cb),
            None => chat,
        };
        Ok(Arc::new(chat) as Arc<dyn ChatProvider>)
    }

    /// Fallback candidates derived from the configured providers, for when the
    /// user set no explicit `agents_defaults.fallbacks`: every other configured
    /// (provider, model) pair — OTHER providers first (a dead key or endpoint
    /// on the primary doesn't sink those), then the primary provider's
    /// remaining models (covers a single bad model). Capped so a
    /// dead primary never serially pays many providers' timeouts; unresolvable
    /// ones (missing key) are skipped later by [`Self::chain_for`].
    #[must_use]
    pub fn auto_fallbacks(&self, exclude: &ModelRef) -> Vec<ModelRef> {
        const MAX: usize = 4;
        let mut specs: Vec<(&String, &ProviderSpec)> = self.specs.iter().collect();
        specs.sort_by(|a, b| a.0.cmp(b.0)); // deterministic order
        let (mut other, mut same) = (Vec::new(), Vec::new());
        for (name, spec) in specs {
            for model in &spec.models {
                if *name == exclude.provider && *model == exclude.model {
                    continue; // never fall back onto the very model that failed
                }
                let m = ModelRef::new(name.clone(), model.clone());
                if *name == exclude.provider {
                    same.push(m);
                } else {
                    other.push(m);
                }
            }
        }
        other.into_iter().chain(same).take(MAX).collect()
    }

    /// Provider-aware parse of a model spec into a [`ModelRef`], most
    /// authoritative rung first:
    /// - `default` already IS this exact id ⇒ use it verbatim.
    /// - `"<p>/<id>"` where the provider named `<p>` ALSO lists the whole spec
    ///   ⇒ `<p>` with the spec intact. The vendor-inside-the-id case, and the
    ///   only one where a listing may beat the split (see below).
    /// - `"<provider>/<id>"` where `<provider>` is configured ⇒ that provider,
    ///   `<id>` as the model.
    /// - a provider explicitly LISTS the spec in its `models` ⇒ that provider,
    ///   with the spec intact (first by name for determinism).
    /// - otherwise, if `default` is set ⇒ that provider with the whole spec as
    ///   the model id (so OpenRouter ids like `"anthropic/claude-…"` stay intact).
    /// - else `None`.
    #[must_use]
    pub fn resolve_model_str(&self, spec: &str, default: Option<&ModelRef>) -> Option<ModelRef> {
        // Some hosts put the vendor INSIDE the model id — NVIDIA NIM serves
        // "nvidia/nemotron-3-ultra-550b-a55b", where the prefix identifies the
        // model, not the provider. When the user also names that provider
        // `nvidia` (the obvious name), the split below ate the half that says
        // WHICH model and asked the host for a bare "nemotron-…" it has never
        // heard of. If the caller's default is already this exact id, it is an
        // authoritative resolution of the whole spec — string surgery cannot
        // improve on it, and re-deriving it 404'd every `model.review` turn.
        if let Some(resolved) = default.filter(|d| d.model == spec) {
            return Some(resolved.clone());
        }
        if let Some((head, tail)) = spec.split_once('/')
            && !tail.is_empty()
            && let Some(prefixed) = self.specs.get(head)
        {
            // The vendor-inside-the-id case, and ONLY it: the provider the
            // prefix names offers this exact string, in its `models:` or its
            // curated catalog (critic I1: NVIDIA's ids are curated). Then the
            // whole spec is one id on that host — `nvidia` offering
            // `nvidia/nemotron-3-ultra-550b-a55b` — and the split would ask NIM
            // for a bare `nemotron-…` it has never heard of. That 404'd every
            // titling call. `id_for` is the config writer's rule too.
            //
            // Deliberately NOT "any provider that lists it beats the split".
            // That version was broader than the bug: with a direct `anthropic`
            // provider AND an `openrouter` one listing `anthropic/claude-opus-4-8`
            // — the shape of this repo's own fixtures, since curated lists carry
            // full `vendor/model` ids — the same spec silently moved from
            // Anthropic to OpenRouter. Both work, so nothing fails; it is a
            // vendor, key and billing switch that shows up only on the invoice.
            // Both rungs are things the operator wrote down, so a tie between
            // DIFFERENT providers is genuinely ambiguous and the prefix, being
            // the more specific statement, keeps it.
            return Some(ModelRef::new(head, prefixed.id_for(head, tail)));
        }
        // No usable prefix: a provider that lists the spec claims it. Prevents
        // pinning an OpenRouter-style `org/model` id onto whatever happens to be
        // primary, which sends it somewhere that 404s it.
        let mut listing: Vec<&String> = self
            .specs
            .iter()
            .filter(|(_, s)| s.models.iter().any(|m| m == spec))
            .map(|(name, _)| name)
            .collect();
        listing.sort();
        if let Some(name) = listing.first() {
            return Some(ModelRef::new((*name).clone(), spec));
        }
        default.map(|d| ModelRef::new(d.provider.clone(), spec))
    }
}

#[path = "provider_registry_plan.rs"]
mod plan;
pub use plan::ChainLink;

#[cfg(test)]
#[path = "provider_registry_tests.rs"]
mod tests;
