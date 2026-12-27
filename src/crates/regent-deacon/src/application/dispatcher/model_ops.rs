//! `model.*` + `providers.*` handlers — catalog, active-model switch, and the
//! configured multi-provider surface (ADR-026).

use super::Dispatcher;
use super::providers_ops::{is_local_server, live_local_models, split_provider_model};
use crate::application::provider_registry::ProviderRegistry;
use crate::domain::config::{DeaconConfig, ProviderKind, starter};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use serde_json::json;
use std::collections::HashMap;

#[path = "catalog_data.rs"]
mod catalog_data;
pub(super) use catalog_data::commands_list;
use catalog_data::model_catalog;

impl Dispatcher {
    /// The active model, `auto_fallback`, plus (when a main model and providers
    /// are configured) the resolved chain: `chain` (each link's host, and
    /// `skipped` with the reason when it cannot run) and a plain-words
    /// `summary`. `without_thinking` is what the model does with thinking
    /// turned off: `stops`, `least` (it always thinks) or `unknown`; `fast_mode`
    /// whether it has a quicker queue: `yes`, `tries` (OpenRouter) or `no`. Older
    /// clients read only `model`. `ready` is false while it has no key to answer
    /// with, `chosen` while nobody picked it and it is only the built-in one.
    pub(super) fn model_get(&self, req: RpcRequest) {
        let mut body = model_report(self.config_snapshot().as_ref(), &self.sessions.model());
        body["ready"] = json!(self.sessions.can_answer());
        let config = self.config_snapshot();
        body["chosen"] = json!(config.is_some_and(|c| c.agents_defaults.primary.is_some()));
        body["without_thinking"] = json!(self.sessions.without_thinking());
        body["fast_mode"] = json!(self.sessions.fast_mode());
        self.send(ok_response(req.id, body));
    }

    /// `model.list`: the static Claude menu (when something can serve it), then
    /// every configured provider's models, a server you run's live ones first.
    /// With a server you run configured it waits on that server, so detached.
    pub(super) fn model_list(&self, req: RpcRequest) {
        let active = self.sessions.model();
        let snapshot = self.config_snapshot();
        let local = |c: &DeaconConfig| c.providers.values().any(is_local_server);
        let Some(cfg) = snapshot.clone().filter(local) else {
            let items = model_items(snapshot.as_ref(), &active, &HashMap::new());
            self.send(ok_response(req.id, json!(items)));
            return;
        };
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let live = live_local_models(&cfg).await;
            let items = model_items(Some(&cfg), &active, &live);
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, json!(items))) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn model_set(&self, req: RpcRequest) {
        let Some(model) = picked_model(&req.params) else {
            self.send(err_response(req.id, -32602, "missing model"));
            return;
        };
        // Calls have a model of their own: theirs is nobody else's, and it
        // stays when the main model changes.
        let save = req.params.get("save") != Some(&json!(false));
        self.sessions.keep_model(!save);
        self.sessions.set_model(model);
        if !save {
            let note = "It answers from your next message, in this program only.";
            let body = json!({"model": model, "persisted": false, "note": note});
            return self.send(ok_response(req.id, body));
        }
        // ONE source of truth: a pick (the composer pill, the status-bar menu,
        // `regent model set`) is also saved, so the Settings Model page and the
        // next start agree with what chat runs.
        let persisted = self.persist_pick(model);
        self.send(ok_response(
            req.id,
            json!({
                "model": model,
                "persisted": persisted,
                "note": if persisted {
                    "Saved as your main model. It answers from your next message."
                } else {
                    "It answers from your next message. It could not be saved, so the next start uses the one before."
                },
            }),
        ));
    }

    /// Whoever adds their first key has no model that can answer yet: this one's
    /// starter becomes theirs. A main model they chose themselves stays.
    pub(super) fn start_with(&self, key: &str) -> Option<String> {
        let cfg = self.config_snapshot()?;
        if self.sessions.can_answer() || cfg.agents_defaults.primary.is_some() {
            return None;
        }
        let (name, spec) = cfg
            .providers
            .iter()
            .find(|(_, spec)| spec.kind.needs_key() && spec.api_key_env == key)?;
        let model = starter(spec.kind)?;
        let picked = format!("{name}/{model}");
        self.sessions.set_model(&picked);
        self.persist_pick(&picked);
        self.sessions.can_answer().then(|| model.to_owned())
    }

    /// Writes a pick through the validated config gate (custom ids also join
    /// the provider's catalog). Fail-open: a write failure leaves the live
    /// switch in place and returns false.
    fn persist_pick(&self, model: &str) -> bool {
        let Some(cfg) = self.config_snapshot() else {
            return false;
        };
        let Ok(home) = std::env::var("REGENT_HOME") else {
            return false;
        };
        let home = std::path::Path::new(&home);
        let (path, value) = saved_pick(&cfg, model);
        match super::config_ops::set_config_path(home, path, &value) {
            Ok((_, config)) => {
                let config = super::config_ops::adopt_custom_models(home, config);
                self.apply_config(config);
                true
            }
            Err(error) => {
                tracing::warn!(%error, model, "could not save the model pick");
                false
            }
        }
    }
}

/// The model a `model.set` names. Regent's own instructions call it `id`, the
/// apps `model`.
fn picked_model(params: &serde_json::Value) -> Option<&str> {
    let named = params.get("model").or_else(|| params.get("id"))?;
    named.as_str().filter(|model| !model.trim().is_empty())
}

fn model_report(cfg: Option<&DeaconConfig>, active: &str) -> serde_json::Value {
    let mut body = json!({"model": active});
    let Some(cfg) = cfg else { return body };
    // Set here too: with one provider there is no chain, but the switch is
    // still on or off.
    body["auto_fallback"] = json!(cfg.agents_defaults.auto_fallback);
    let report = crate::application::chain_report::chain_report_for(cfg, active);
    if let Some(Ok(serde_json::Value::Object(fields))) = report.map(serde_json::to_value) {
        body.as_object_mut().unwrap().extend(fields);
    }
    body
}

/// Where a pick is saved: the main model on the provider that will answer it,
/// or the plain `model.default` when no main model is set. Regent used to keep
/// a name without its provider only until it closed, so `regent model set`,
/// which starts an engine of its own, said "applied" and changed nothing.
fn saved_pick(cfg: &DeaconConfig, model: &str) -> (&'static str, serde_json::Value) {
    let named = split_provider_model(cfg, model).or_else(|| {
        let primary = cfg.agents_defaults.primary.as_ref()?;
        let picked = ProviderRegistry::from_config(&cfg.providers)
            .resolve_model_str(model, Some(primary))?;
        Some((picked.provider, picked.model))
    });
    match named {
        Some((provider, id)) => (
            "agents_defaults.primary",
            primary_for_pick(cfg, &provider, &id),
        ),
        None => ("model.default", json!(model)),
    }
}

fn model_items(
    snapshot: Option<&DeaconConfig>,
    active: &str,
    live: &HashMap<String, Vec<String>>,
) -> Vec<serde_json::Value> {
    {
        // The static Claude menu is only offered when something can actually
        // serve those ids: an anthropic-kind provider in config, or the legacy
        // no-config boot (single Anthropic provider from ANTHROPIC_API_KEY).
        // Otherwise every entry is dead on arrival — a pick fails at call time.
        let claude_live = snapshot.as_ref().is_none_or(|cfg| {
            cfg.providers
                .values()
                .any(|spec| spec.kind == ProviderKind::Anthropic)
        });
        let mut items: Vec<_> = if claude_live {
            model_catalog()
                .iter()
                .map(
                    |(id, label)| json!({"id": id, "display_name": label, "current": *id == active}),
                )
                .collect()
        } else {
            Vec::new()
        };
        // Merge each provider's EFFECTIVE catalog — the same one the Settings
        // Model page shows (providers.models): the configured `models:` PLUS the
        // kind's curated defaults (nvidia's glm/nemotron, ollama's cloud tags).
        // Listing only `spec.models` left the composer picker near-empty while
        // Settings was full — the two must agree. Each id is "<provider>/<model>"
        // so it round-trips through model.set. Blanks skipped; deduped; sorted.
        // A server you run adds what it reports right now (`live`).
        if let Some(cfg) = snapshot {
            let mut seen = std::collections::HashSet::new();
            let mut provider_ids: Vec<String> = Vec::new();
            for (name, spec) in &cfg.providers {
                let pulled = live.get(name).into_iter().flatten().map(String::as_str);
                for m in pulled
                    .chain(spec.models.iter().map(String::as_str))
                    .chain(spec.curated_defaults().iter().copied())
                {
                    if m.trim().is_empty() {
                        continue;
                    }
                    let id = format!("{name}/{m}");
                    if seen.insert(id.clone()) {
                        provider_ids.push(id);
                    }
                }
            }
            provider_ids.sort();
            items.extend(provider_ids.into_iter().map(|id| {
                let current = id == active;
                json!({"id": id, "display_name": id, "current": current})
            }));
        }
        items
    }
}

/// The `agents_defaults.primary` a pick saves. A pick names a model, not a
/// key: on the main model's provider it keeps the key chosen there. Saving
/// only `{provider, model}` dropped it, so a pick, and the next start, went
/// back to key 1 (live, 2026-12-17).
fn primary_for_pick(cfg: &DeaconConfig, provider: &str, model_id: &str) -> serde_json::Value {
    let mut value = json!({"provider": provider, "model": model_id});
    let slot = cfg
        .agents_defaults
        .primary
        .as_ref()
        .filter(|p| p.provider == provider)
        .and_then(|p| p.key_slot);
    if let Some(slot) = slot {
        value["key_slot"] = json!(slot);
    }
    value
}

#[cfg(test)]
#[path = "model_ops_local_tests.rs"]
mod local_tests;
