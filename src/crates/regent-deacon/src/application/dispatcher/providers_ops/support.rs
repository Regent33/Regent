//! Helpers for the providers.* handlers. Split for the file-size rule.

use crate::domain::config::DeaconConfig;
use serde_json::json;
use std::collections::HashMap;

/// Build the `{ provider: [models] }` catalog: live models (servers you run)
/// lead, then the provider's configured `models:`, then the kind's curated
/// defaults — deduped, preserving that order.
pub(super) fn providers_models_map(
    cfg: &DeaconConfig,
    live: &HashMap<String, Vec<String>>,
) -> serde_json::Value {
    fn add(models: &mut Vec<String>, m: &str) {
        // Blanks never reach a picker: a config poisoned by the pre-fix
        // adoption bug (bug #9) may carry "" in `models:` — heal on read.
        if !m.trim().is_empty() && !models.iter().any(|x| x == m) {
            models.push(m.to_owned());
        }
    }
    let mut map = serde_json::Map::new();
    for (name, spec) in &cfg.providers {
        let mut models: Vec<String> = Vec::new();
        if let Some(pulled) = live.get(name) {
            for m in pulled {
                add(&mut models, m);
            }
        }
        for m in &spec.models {
            add(&mut models, m);
        }
        for &d in spec.curated_defaults() {
            add(&mut models, d);
        }
        map.insert(name.clone(), json!(models));
    }
    serde_json::Value::Object(map)
}

/// Splits a `"provider/model"` id against the CONFIGURED provider names —
/// model ids themselves contain slashes ("z-ai/glm-5.2"), so only a prefix
/// matching a real provider name splits. `None` for bare/unknown ids.
pub(crate) fn split_provider_model(
    cfg: &crate::domain::config::DeaconConfig,
    model: &str,
) -> Option<(String, String)> {
    cfg.providers.iter().find_map(|(name, spec)| {
        let rest = model
            .strip_prefix(&format!("{name}/"))
            .filter(|rest| !rest.is_empty())?;
        // The App shows `nvidia/nemotron-x` for NVIDIA's own `nvidia/nemotron-x`
        // (the provider named once). That label typed back means the offered
        // id that starts with the provider's name, curated or listed.
        Some((name.clone(), spec.id_for(name, rest)))
    })
}
