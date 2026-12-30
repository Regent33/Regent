//! The pending key moves: which providers still read a generic var they no
//! longer own. Split from `key_migration.rs` (listing vs. moving).

use crate::domain::config::{DeaconConfig, MAX_KEY_SLOTS, ProviderKind, ProviderSpec};
use serde::Serialize;

pub(super) const MODEL_KEY: &str = "REGENT_API_KEY";
pub(super) const SPEECH_KEY: &str = "REGENT_SPEECH_API_KEY";
const SEARCH_KEY: &str = "REGENT_SEARCH_API_KEY";

/// One generic var a provider used to read, and the provider's own var.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Migration {
    pub from: String,
    pub to: String,
    pub provider: String,
    pub reason: String,
    /// Moving it also points this provider's `api_key_env` at `to` (a legacy
    /// binding to the generic var); setting `to` alone does not.
    pub rebind: bool,
}

fn entry(from: &str, to: &str, provider: &str) -> Migration {
    Migration {
        from: from.to_owned(),
        to: to.to_owned(),
        provider: provider.to_owned(),
        reason: format!(
            "{provider} has no key of its own. If {from} holds your {provider} key, move it \
             to {to}; if not, set {to} instead"
        ),
        rebind: false,
    }
}

/// A hosted provider on its own host is bound to the generic var. With several
/// of them it can be only one's, and the others have been sent that provider's
/// key; alone, it is still the legacy binding the provider's own var replaces.
fn legacy_entry(provider: &str, to: &str, all: &[&str]) -> Migration {
    let lead = match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            let who = if rest.len() == 1 { "both " } else { "" };
            format!(
                "{MODEL_KEY} is bound to {who}{} and {last}; it can belong to only one. If it",
                rest.join(", ")
            )
        }
        _ => format!("{provider} has no key of its own. If {MODEL_KEY}"),
    };
    // Config still points the provider at the generic var, so setting `to`
    // alone changes nothing it sends: Move is what repoints it (critic K2).
    let reason = format!(
        "{lead} holds your {provider} key, move it to {to}; if not, set {to}, then press \
         Move to point {provider} at it"
    );
    Migration {
        from: MODEL_KEY.to_owned(),
        to: to.to_owned(),
        provider: provider.to_owned(),
        reason,
        rebind: true,
    }
}

pub(super) type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

fn is_set(env: Env, var: &str) -> bool {
    env(var).is_some_and(|v| !v.trim().is_empty())
}

/// Does the provider talk to its own host (no `base_url`, or one the host table
/// issues its own key var for)? Another host makes the generic var that
/// custom endpoint's own key, not a legacy binding.
fn on_own_host(spec: &ProviderSpec) -> bool {
    spec.base_url
        .as_deref()
        .is_none_or(|base| regent_kernel::key_var_for_host(base) == Some(spec.kind.key_env_var()))
}

/// Is any slot of `base` (`BASE`, `BASE_2` ... `BASE_N`) filled?
pub(super) fn slots_set(env: Env, base: &str) -> bool {
    is_set(env, base) || (2..=MAX_KEY_SLOTS).any(|n| is_set(env, &format!("{base}_{n}")))
}

/// Every pair that needs moving. Pure given `cfg` and `env`.
pub(super) fn migrations(cfg: &DeaconConfig, env: Env) -> Vec<Migration> {
    let mut found = Vec::new();
    // Model providers. The registry reads exactly the var `api_key_env` names
    // (empty = keyless, so no entry), hence three cases: the kind the vision
    // route and legacy chat follow, which now reads only its own var; two or
    // more hosted providers bound to the one generic var; and a config with no
    // `providers:` map at all, whose provider read the generic key.
    if is_set(env, MODEL_KEY) {
        let mut names: Vec<_> = cfg.providers.iter().collect();
        names.sort_by_key(|(name, _)| name.as_str());
        let shared: Vec<&str> = names
            .iter()
            .filter(|(_, s)| s.kind.needs_key() && s.api_key_env.trim() == MODEL_KEY)
            .filter(|(_, s)| on_own_host(s))
            .map(|(name, _)| name.as_str())
            .collect();
        for (name, spec) in names {
            let own = spec.kind.key_env_var();
            let bound = spec.api_key_env.trim();
            if shared.contains(&name.as_str()) {
                found.push(legacy_entry(name, own, &shared));
            } else if bound == own
                && spec.kind == cfg.model.provider
                && spec.kind.needs_key()
                && !slots_set(env, own)
            {
                found.push(entry(MODEL_KEY, own, name));
            }
        }
        let kind = env("REGENT_PROVIDER")
            .and_then(|v| ProviderKind::parse(v.trim()))
            .unwrap_or(cfg.model.provider);
        if cfg.providers.is_empty() && kind.needs_key() && !slots_set(env, kind.key_env_var()) {
            found.push(entry(MODEL_KEY, kind.key_env_var(), kind.name()));
        }
    }
    // Search: only an explicitly chosen provider read the generic search key.
    if is_set(env, SEARCH_KEY)
        && let Some(name) = env("REGENT_SEARCH_PROVIDER")
        && let Some(provider) = regent_tools::infra::search_providers::provider_from_name(&name)
        && let Some(own) = provider.key_env()
        && !is_set(env, own)
    {
        found.push(entry(SEARCH_KEY, own, provider.name()));
    }
    // Speech: a named provider's chain ended in the speech key, then the model key.
    if let Some(from) = [SPEECH_KEY, MODEL_KEY].into_iter().find(|v| is_set(env, v)) {
        let mut seen: Vec<String> = Vec::new();
        for id in [&cfg.speech.asr.provider, &cfg.speech.tts.provider] {
            let id = id.trim().to_lowercase();
            let own = regent_speech::catalog::find(&id).and_then(|p| p.key_var);
            if let Some(own) = own
                && own != SPEECH_KEY
                && !is_set(env, own)
                && !seen.contains(&id)
            {
                found.push(entry(from, own, &format!("{id} speech")));
                seen.push(id);
            }
        }
    }
    found
}
