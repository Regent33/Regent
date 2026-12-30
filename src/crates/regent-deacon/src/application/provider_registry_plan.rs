//! Which models chat falls to behind the one picked, and what the user is told
//! about it. A child of `provider_registry` (via #[path]) so it reads the
//! registry's own specs; the live router and the `model.get` report both ask
//! here, so what Settings shows is what routing does.

use super::{ProviderRegistry, RegistryError};
use regent_kernel::ModelRef;
use regent_providers::{ActiveChangeFn, ChatProvider, Unavailable, gone};
use serde::Serialize;
use std::sync::Arc;

/// One link of the chain as the user should see it. Never carries a key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChainLink {
    pub provider: String,
    pub model: String,
    /// `provider/model` with the provider named once (`nvidia/nemotron-…`, not
    /// `nvidia/nvidia/nemotron-…`), plus `#n` when pinned to a key slot.
    pub label: String,
    /// The host that answers: the provider kind's own, or its `base_url`.
    pub host: Option<String>,
    /// Plain words for why this link cannot run (no key, not configured).
    pub skipped: Option<String>,
}

impl ProviderRegistry {
    /// The model a turn runs on: `spec` (what the app holds as the active
    /// model, usually `provider/model`) resolved against the configured
    /// providers, else the main model itself.
    #[must_use]
    pub fn pick(&self, spec: &str, primary: &ModelRef) -> ModelRef {
        let picked = self
            .resolve_model_str(spec, Some(primary))
            .unwrap_or_else(|| primary.clone());
        // A pick names a model, not a key: on the main model's provider it
        // uses the key the owner chose there. It resolved with no slot, so
        // with key 2 pinned every turn tried key 1 first (an empty balance,
        // HTTP 402) and reached key 2 only as a fallback (live, 2026-12-17).
        match primary.key_slot {
            Some(slot) if picked.provider == primary.provider && picked.key_slot.is_none() => {
                picked.with_key_slot(slot)
            }
            _ => picked,
        }
    }

    /// The links to chain behind `picked`, in order: the main model when
    /// another was picked, then the user's explicit `fallbacks`, then (only
    /// with none written down, and `auto` on) the other configured models.
    /// Deduped by (provider, model). Keys are not checked here: `chain_for`
    /// skips a link it cannot resolve, and `chain_report` says which.
    #[must_use]
    pub fn fallback_list(
        &self,
        picked: &ModelRef,
        primary: &ModelRef,
        explicit: &[ModelRef],
        auto: bool,
    ) -> Vec<ModelRef> {
        let mut list = Vec::new();
        if picked != primary {
            list.push(primary.clone());
        }
        list.extend(explicit.iter().filter(|f| *f != picked).cloned());
        if auto && explicit.is_empty() {
            for m in self.auto_fallbacks(picked) {
                if !list
                    .iter()
                    .any(|f| f.provider == m.provider && f.model == m.model)
                {
                    list.push(m);
                }
            }
        }
        list
    }

    /// The chain a turn runs through. If the picked model cannot run (its
    /// provider has no key, or is not configured) the turn fails, saying so.
    /// It is never handed to another provider: the user chose this one, and a
    /// quiet move to the legacy host (OpenRouter) is the "I switched and it is
    /// still on openrouter" failure. A missing key in a LATER link is only
    /// skipped, as before.
    #[must_use]
    pub fn route(
        &self,
        picked: &ModelRef,
        fallbacks: &[ModelRef],
        on_change: Option<ActiveChangeFn>,
    ) -> Arc<dyn ChatProvider> {
        self.chain_for(picked, fallbacks, on_change)
            .unwrap_or_else(|e| {
                tracing::warn!(model = %picked, %e, "picked model cannot run; failing the turn");
                Arc::new(Unavailable::new(picked.model.clone(), e.to_string()))
            })
    }

    /// The chain `route` would build, one entry per link: the picked model,
    /// then `fallbacks`, each with its host and, when it cannot run, why.
    #[must_use]
    pub fn chain_report(&self, picked: &ModelRef, fallbacks: &[ModelRef]) -> Vec<ChainLink> {
        let missing = |m: &ModelRef| {
            // The main model's own trouble is told when it is asked.
            let gone = m != picked && gone::is_gone(&m.provider, &m.model);
            gone.then(|| format!("{} says your key can't use this model", m.provider))
        };
        std::iter::once(picked)
            .chain(fallbacks)
            .map(|m| ChainLink {
                provider: m.provider.clone(),
                model: m.model.clone(),
                label: label(m),
                host: self.specs.get(&m.provider).map(host_of),
                skipped: (self.spec_and_key(m).err().map(|e| why(&e))).or_else(|| missing(m)),
            })
            .collect()
    }
}

fn label(m: &ModelRef) -> String {
    let base = if m.model.starts_with(&format!("{}/", m.provider)) {
        m.model.clone()
    } else {
        format!("{}/{}", m.provider, m.model)
    };
    m.key_slot.map_or(base.clone(), |n| format!("{base}#{n}"))
}

fn why(e: &RegistryError) -> String {
    match e {
        RegistryError::MissingKey { env, .. } => format!("no key (set {env})"),
        RegistryError::LockedKey { why, .. } => why.clone(),
        RegistryError::UnknownProvider(p) => format!("provider '{p}' is not configured"),
        RegistryError::EmptyChain => "nothing to run".to_owned(),
    }
}

/// `https://integrate.api.nvidia.com/v1/…` → `integrate.api.nvidia.com`.
fn host_of(spec: &crate::domain::config::ProviderSpec) -> String {
    let base = spec
        .base_url
        .as_deref()
        .unwrap_or_else(|| spec.kind.openai_base_path().0);
    let rest = base.split_once("://").map_or(base, |(_, rest)| rest);
    rest.split('/').next().unwrap_or(rest).to_owned()
}

#[cfg(test)]
#[path = "provider_registry_plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "provider_registry_local_tests.rs"]
mod local_tests;
