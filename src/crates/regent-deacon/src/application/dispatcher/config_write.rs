//! The one validated, locked writer for config.yaml. Split from `config_ops`
//! (the `config.set` RPC) for the file-size rule; `config_ops` re-exports
//! `set_config_path(s)` so callers keep one import path.

use crate::domain::admin_policy::Caller;
use crate::domain::config::{DeaconConfig, owner_only_changes};
use std::path::Path;

/// Set `dotted.path = value` in config.yaml, VALIDATE the whole file against
/// `DeaconConfig`, and only then write. Returns `("path=value", parsed config)`
/// on success — the caller feeds the parsed config to the live-reload hook —
/// or a human error (invalid enum, unknown key, wrong type) with disk untouched.
/// `pub(super)` so `env.set`'s provider auto-add goes through this same gate
/// instead of growing a second config-write path.
pub fn set_config_path(
    home: &Path,
    path: &str,
    value: &serde_json::Value,
) -> Result<(String, DeaconConfig), String> {
    set_config_paths(
        home,
        std::slice::from_ref(&(path.to_owned(), value.clone())),
    )
}

/// Several keys in ONE locked, validated transaction.
///
/// Not a convenience: a command that sets four related keys (setup's provider +
/// model + base_url + constitution) one call at a time is four transactions, so
/// a refusal on the third leaves the first two applied — a half-configured
/// install. All-or-nothing here, and one process spawn instead of four for the
/// offline caller.
pub fn set_config_paths(
    home: &Path,
    edits: &[(String, serde_json::Value)],
) -> Result<(String, DeaconConfig), String> {
    set_config_paths_as(home, edits, Caller::Owner)
}

/// [`set_config_paths`] on behalf of `caller`. For the agent, an edit that
/// changes an owner-only field ([`owner_only_changes`]) is refused with disk
/// untouched — judged inside the lock, against the revision being replaced.
pub(crate) fn set_config_paths_as(
    home: &Path,
    edits: &[(String, serde_json::Value)],
    caller: Caller,
) -> Result<(String, DeaconConfig), String> {
    if edits.is_empty() {
        return Err("no keys to set".to_owned());
    }
    // The agent's write is refused as owner-only further in; this is the
    // owner's own plain write, which still may not grant consent.
    if !caller.is_agent()
        && edits
            .iter()
            .any(|(path, value)| grants_consent(path, value))
    {
        return Err(CONSENT_ONLY_AFTER_NOTICE.to_owned());
    }
    set_config_with(home, caller, |_| Ok(edits.to_vec()))
}

const CONSENT_ONLY_AFTER_NOTICE: &str = "Gatekeeper consent is given only after its notice: run `regent gatekeeper on` or `regent gatekeeper shadow` (plan section 10.3).";

/// Whether a plain edit grants Gatekeeper consent: the leaf, or a whole
/// section carrying it. Only `gatekeeper.set`, after the notice, may.
fn grants_consent(path: &str, value: &serde_json::Value) -> bool {
    let truthy = |v: &serde_json::Value| {
        v.as_bool() == Some(true)
            || v.as_str()
                .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "true" | "yes" | "on"))
    };
    match path {
        "gatekeeper.consent" => truthy(value),
        "gatekeeper" => value.get("consent").is_some_and(truthy),
        _ => false,
    }
}

/// The edits to make, decided from the revision on disk: `plan` runs INSIDE
/// the lock with that revision parsed (`None` when it no longer parses, so an
/// owner can still repair a broken file with plain path edits). A caller that
/// builds a whole section must build it here, never from an in-memory
/// snapshot: another deacon (the App's, the CLI's) may have written since, and
/// writing the snapshot back silently undoes that write.
pub(crate) fn set_config_with(
    home: &Path,
    caller: Caller,
    plan: impl FnOnce(Option<&DeaconConfig>) -> Result<Vec<(String, serde_json::Value)>, String>,
) -> Result<(String, DeaconConfig), String> {
    let file = home.join("config.yaml");
    let mut planned: Vec<(String, serde_json::Value)> = Vec::new();
    // The READ happens inside the lock (see `mutate_config_locked`): locking
    // only the write still loses an update when two writers interleave, because
    // both start from the same revision. Validation stops a BAD write; this is
    // what stops a LOST one.
    let mut parsed: Option<DeaconConfig> = None;
    crate::infra::config_offline::mutate_config_locked(&file, |current| {
        // No config yet → start from the serialized defaults, same as the loader.
        let raw = if current.is_empty() {
            serde_yaml::to_string(&DeaconConfig::default()).map_err(|e| e.to_string())?
        } else {
            current.to_owned()
        };
        let mut doc: serde_yaml::Value = serde_yaml::from_str(&raw)
            .map_err(|e| format!("config.yaml is not valid YAML: {e}"))?;
        let before = serde_yaml::from_str::<DeaconConfig>(&raw).ok();
        planned = plan(before.as_ref())?;
        if planned.is_empty() {
            return Err("no keys to set".to_owned());
        }
        for (path, value) in &planned {
            let yaml_value = serde_yaml::to_value(value).map_err(|e| e.to_string())?;
            set_path(&mut doc, path, yaml_value)?;
        }
        // THE GATE: prove the edited file still parses as the real config type.
        let gate = |doc: &serde_yaml::Value| {
            let out = serde_yaml::to_string(doc).map_err(|e| e.to_string())?;
            serde_yaml::from_str::<DeaconConfig>(&out)
                .map(|cfg| (out, cfg))
                .map_err(|e| format!("rejected — this would break config.yaml: {e}"))
        };
        let (mut out, mut cfg) = gate(&doc)?;
        if calls_stay_behind(before.as_ref(), &cfg, &planned) {
            set_path(&mut doc, CALL_MODEL, serde_yaml::Value::from(""))?;
            (out, cfg) = gate(&doc)?;
        }
        if caller.is_agent() {
            let before = before
                .as_ref()
                .ok_or("config.yaml does not parse; the owner must repair it")?;
            let owner_only = owner_only_changes(before, &cfg);
            if !owner_only.is_empty() {
                return Err(format!(
                    "{} is owner-only: the agent can't change it. Tell the user to run \
                     `regent config set <path> <value>` themselves.",
                    owner_only.join(", ")
                ));
            }
        }
        // Semantic bounds serde can't express (e.g. key_slot within MAX_KEY_SLOTS).
        cfg.agents_defaults
            .validate()
            .map_err(|e| format!("rejected — {e}"))?;
        cfg.gatekeeper
            .validate()
            .map_err(|e| format!("rejected — {e}"))?;
        cfg.swarm
            .validate()
            .map_err(|e| format!("rejected — {e}"))?;
        // Only when it is being set: removing a provider must stay possible.
        if before.as_ref().map(|b| &b.gateway) != Some(&cfg.gateway) {
            cfg.gateway
                .validate(&cfg.providers)
                .map_err(|e| format!("rejected — {e}"))?;
        }
        cfg.model
            .validate_side(before.as_ref().map(|b| &b.model), &cfg.providers)
            .map_err(|e| format!("rejected — {e}"))?;
        for (name, group) in &cfg.mom {
            if before.as_ref().and_then(|b| b.mom.get(name)) != Some(group) {
                (group.validate(name)).map_err(|e| format!("rejected — {e}"))?;
            }
        }
        parsed = Some(cfg);
        Ok(out)
    })?;
    let parsed = parsed.ok_or_else(|| "config write produced no config".to_owned())?;
    let changed = planned
        .iter()
        .map(|(p, v)| format!("{p}={v}"))
        .collect::<Vec<_>>()
        .join(", ");
    Ok((changed, parsed))
}

const CALL_MODEL: &str = "speech.call.fast_model";

/// Whether another main model is being chosen while calls have one of their
/// own: then they follow. The owner chose Terra and Regent anywhere and Butler
/// went on with the model picked for them weeks before (2026-12-27).
fn calls_stay_behind(
    before: Option<&DeaconConfig>,
    now: &DeaconConfig,
    planned: &[(String, serde_json::Value)],
) -> bool {
    let main = |cfg: &DeaconConfig| match &cfg.agents_defaults.primary {
        Some(main) => (main.provider.clone(), main.model.clone()),
        None => (String::new(), cfg.model.default.clone()),
    };
    let named = planned.iter().any(|(path, _)| path.starts_with("speech"));
    !named
        && !now.speech.call.fast_model.trim().is_empty()
        && before.is_some_and(|before| main(before) != main(now))
}

/// Set a dotted path in a YAML mapping, creating intermediate maps as needed.
fn set_path(
    doc: &mut serde_yaml::Value,
    path: &str,
    value: serde_yaml::Value,
) -> Result<(), String> {
    let segments: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
    if segments.is_empty() {
        return Err("empty path".to_owned());
    }
    let mut cur = doc;
    for seg in &segments[..segments.len() - 1] {
        let map = cur
            .as_mapping_mut()
            .ok_or_else(|| format!("'{seg}' is not a config section"))?;
        let key = serde_yaml::Value::from(*seg);
        if !map.get(&key).is_some_and(serde_yaml::Value::is_mapping) {
            map.insert(key.clone(), serde_yaml::Value::Mapping(Default::default()));
        }
        cur = map.get_mut(&key).unwrap();
    }
    let last = *segments.last().unwrap();
    cur.as_mapping_mut()
        .ok_or_else(|| format!("parent of '{last}' is not a config section"))?
        .insert(serde_yaml::Value::from(last), value);
    Ok(())
}

#[cfg(test)]
#[path = "tests/config_write.rs"]
mod tests;
