//! `config.set` — the ONLY validated path for the agent to change config.yaml.
//! It sets a dotted scalar path, then proves the WHOLE file still deserializes
//! into `DeaconConfig` (the exact type startup parses, with `deny_unknown_fields`
//! + the provider enum) BEFORE touching disk. So an agent-driven change can
//!   never brick the next launch with an invalid enum, a typo'd key, or a wrong
//!   type — the write is rejected with that same error instead. Freehand YAML
//!   edits (file_edit/terminal) have no such guard, which is why the agent must
//!   use this method for config changes.

use super::Dispatcher;
pub use super::config_write::{set_config_path, set_config_paths};
pub(crate) use super::config_write::{set_config_paths_as, set_config_with};
use crate::domain::config::DeaconConfig;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use serde_json::json;
use std::path::Path;

impl Dispatcher {
    pub(super) fn config_set(&self, req: RpcRequest) {
        let Some(path) = req.params.get("path").and_then(|v| v.as_str()) else {
            self.send(err_response(
                req.id,
                -32602,
                "missing path (dotted, e.g. 'model.provider' or 'context.max_tokens')",
            ));
            return;
        };
        let Some(value) = req.params.get("value") else {
            self.send(err_response(req.id, -32602, "missing value"));
            return;
        };
        let Ok(home) = std::env::var("REGENT_HOME") else {
            self.send(err_response(req.id, -32000, "REGENT_HOME is not set"));
            return;
        };
        let edit = [(path.to_owned(), value.clone())];
        match set_config_paths_as(Path::new(&home), &edit, self.caller) {
            Ok((changed, config)) => {
                // A CUSTOM model applied as primary/fallback (free-text entry —
                // no catalog offers it) joins its provider's `models:` list, so
                // every picker (desktop dropdown, `regent model list`) can offer
                // it from now on instead of it living only in agents_defaults.
                let config = if path.starts_with("agents_defaults") {
                    adopt_custom_models(Path::new(&home), config)
                } else {
                    config
                };
                // Applying a new PRIMARY re-points the ACTIVE model too. Chat
                // resolves through `current_model`; left alone it keeps naming
                // the old model, which silently demotes the just-applied
                // primary to a fallback — and the composer pill / status bar
                // honestly keep showing the stale model.
                let model = chosen_model(path, &config);
                // Refresh the in-process snapshot + live routing, so the change
                // reaches the NEXT session/turn without a restart; the model
                // moves after the routing (critic M1).
                self.apply_config_and_model(config, model);
                self.send(ok_response(
                    req.id,
                    json!({
                        "changed": changed,
                        "note": "Saved. It holds from your next message, in open chats too.",
                    }),
                ));
            }
            // Validation failures are the user's/agent's to fix → -32602 with
            // the verbatim serde message (it names the bad enum + valid options).
            Err(e) => self.send(err_response(req.id, -32602, e)),
        }
    }
}

/// The main model, when a save at `path` is one that names it: the whole of
/// it, its name alone, or the block around it.
fn chosen_model(path: &str, config: &DeaconConfig) -> Option<String> {
    let names_it = path == "agents_defaults" || path.starts_with("agents_defaults.primary");
    let main = config.agents_defaults.primary.as_ref()?;
    names_it.then(|| format!("{}/{}", main.provider, main.model))
}

/// Persists any primary/fallback model no catalog offers (neither its
/// provider's configured `models:` nor the kind's curated defaults) into
/// `providers.<name>.models`, through the same validated gate. Fail-open: an
/// adoption failure keeps the already-successful agents_defaults write and the
/// config it produced. Refs naming an unknown provider are skipped — the
/// registry reports those at resolve time.
pub(super) fn adopt_custom_models(home: &Path, config: DeaconConfig) -> DeaconConfig {
    let refs: Vec<_> = config
        .agents_defaults
        .primary
        .iter()
        .chain(&config.agents_defaults.fallbacks)
        .cloned()
        .collect();
    let mut current = config;
    for r in refs {
        // An unfilled free-text row ("+ Add fallback" on a catalog-less
        // provider) carries model "" — never a model to adopt; adopting it
        // poisoned the provider's catalog with a blank, unpickable entry
        // (bug #9's root cause).
        if r.model.trim().is_empty() {
            continue;
        }
        let Some(spec) = current.providers.get(&r.provider) else {
            continue;
        };
        // Offered already, or a curated id's shown label with the provider's
        // name cut off: a broken bare id, never a custom one (critic I1).
        if spec.offers(&r.model) || spec.id_for(&r.provider, &r.model) != r.model {
            continue;
        }
        let mut models = spec.models.clone();
        models.push(r.model.clone());
        let path = format!("providers.{}.models", r.provider);
        match set_config_path(home, &path, &json!(models)) {
            Ok((_, parsed)) => current = parsed,
            Err(error) => tracing::warn!(%error, model = %r.model, "custom-model adoption failed"),
        }
    }
    current
}

#[cfg(test)]
#[path = "config_ops_tests.rs"]
mod tests;
