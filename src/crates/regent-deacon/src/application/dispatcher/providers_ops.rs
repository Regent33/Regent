//! `providers.*` handlers — the configured multi-provider surface
//! (ADR-026): list, per-provider model catalog, and connectivity test.
//! Split from `model_ops.rs` (file-size rule).

use super::Dispatcher;
use crate::application::provider_registry::ProviderRegistry;
use crate::domain::config::ProviderKind;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::{ChatMessage, ModelRef};
use regent_providers::{ChatProvider, ChatRequest};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

impl Dispatcher {
    /// `providers.catalog` — every SUPPORTED provider kind (not just the
    /// configured ones): wire name, conventional key env var, default host,
    /// and the curated model list. This is what the setup wizard's pickers
    /// render on a fresh install, when `providers.list` is empty.
    pub(super) fn providers_catalog(&self, req: RpcRequest) {
        use crate::domain::config::ProviderModels;
        let kinds: Vec<_> = ProviderKind::ALL
            .iter()
            .map(|k| {
                json!({
                    "name": k.name(),
                    "key_env": k.key_env_var(),
                    "host": k.openai_base_path().0,
                    "needs_key": k.needs_key(),
                    "key_page": k.key_hint().url,
                    "key_shape": k.key_hint().shape,
                    "models": k.default_models(),
                })
            })
            .collect();
        self.send(ok_response(req.id, json!(kinds)));
    }

    /// `providers.list` — the configured multi-provider map (ADR-026), each with
    /// whether its API-key env var is currently set (never the key itself).
    /// Sorted by name for stable output.
    pub(super) fn providers_list(&self, req: RpcRequest) {
        let Some(cfg) = self.config_snapshot() else {
            self.send(err_response(req.id, -32000, "config not wired"));
            return;
        };
        let mut rows: Vec<(&String, serde_json::Value)> = cfg
            .providers
            .iter()
            .map(|(name, spec)| {
                // A plan is only here while its owner is signed in.
                let key_present = spec.kind == ProviderKind::ChatGpt
                    || std::env::var(&spec.api_key_env).is_ok_and(|v| !v.is_empty());
                // Hide blank model ids from the Settings editor — a poisoned
                // `models: ['']` is never something the user typed, and a
                // Settings save of the filtered list heals it out of config.
                let models: Vec<&String> = spec
                    .models
                    .iter()
                    .filter(|m| !m.trim().is_empty())
                    .collect();
                (
                    name,
                    json!({
                        "name": name,
                        "kind": spec.kind,
                        "base_url": spec.base_url,
                        "api_key_env": spec.api_key_env,
                        "key_present": key_present,
                        "models": models,
                    }),
                )
            })
            .collect();
        rows.sort_by(|a, b| a.0.cmp(b.0));
        let items: Vec<_> = rows.into_iter().map(|(_, v)| v).collect();
        self.send(ok_response(req.id, json!(items)));
    }

    /// `providers.models` — the EFFECTIVE pickable model catalog per configured
    /// provider: `{ "<name>": ["model", …] }`. The provider's own `models:`
    /// entries come FIRST (user curation leads the list), then the curated
    /// defaults for its kind fill in (deduped) so the dropdown always offers
    /// the wider catalog. An `ollama`-kind provider pointed at ollama.com gets
    /// the HOSTED catalog instead of the local kind's empty default. Read-only
    /// + additive: these defaults are NEVER persisted (config.set only writes
    ///   the path it's handed).
    pub(super) fn providers_models(&self, req: RpcRequest) {
        let Some(cfg) = self.config_snapshot() else {
            self.send(err_response(req.id, -32000, "config not wired"));
            return;
        };
        // A server you run (local Ollama, llama.cpp, LM Studio…) offers whatever
        // it has pulled or loaded — not a static list — so ask it live. When
        // none is configured, answer synchronously (no network).
        if !cfg.providers.values().any(is_local_server) {
            self.send(ok_response(
                req.id,
                providers_models_map(&cfg, &HashMap::new()),
            ));
            return;
        }
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let live = live_local_models(&cfg).await;
            let payload = providers_models_map(&cfg, &live);
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, payload)) {
                out_tx.send(line).ok();
            }
        });
    }

    /// `providers.test` — resolve `name` (a provider name → its first model, or a
    /// `"provider/model"` id) through a registry built from config, then send a
    /// tiny live completion to confirm the key + endpoint actually work. Returns
    /// `{ok, model, error?}` (never a transport error — the failure is the result).
    pub(super) fn providers_test(&self, req: RpcRequest) {
        let Some(cfg) = self.config_snapshot() else {
            self.send(err_response(req.id, -32000, "config not wired"));
            return;
        };
        let Some(target) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing name"));
            return;
        };
        let registry = ProviderRegistry::from_config(&cfg.providers);
        // "provider/model" id, else a bare provider name → its first model.
        let model_ref = registry.resolve_model_str(target, None).or_else(|| {
            cfg.providers
                .get(target)
                .and_then(first_configured_model)
                .map(|m| ModelRef::new(target, m))
        });
        let Some(model_ref) = model_ref else {
            self.send(err_response(
                req.id,
                -32602,
                format!("unknown provider or no models for '{target}'"),
            ));
            return;
        };
        let provider = match registry.provider_for(&model_ref) {
            Ok(p) => p,
            Err(error) => {
                self.send(ok_response(
                    req.id,
                    json!({"ok": false, "model": model_ref.to_string(), "error": error.to_string()}),
                ));
                return;
            }
        };
        // Detached: a dead endpoint can hang for its full transport timeout,
        // and the serial read loop must never block on network I/O.
        let out_tx = self.out_tx.clone();
        let store = Arc::clone(self.sessions.store_handle());
        tokio::spawn(async move {
            let mut request = ChatRequest::new(String::new(), vec![ChatMessage::user("ping")]);
            request.max_tokens = Some(8);
            let result = match provider.complete(&request).await {
                Ok(response) => {
                    let usage = &response.usage;
                    if let Err(error) = store.record_unscoped_usage(
                        i64::from(usage.prompt_tokens),
                        i64::from(usage.completion_tokens),
                        usage.prompt_tokens > 0,
                    ) {
                        tracing::warn!(%error, "recording provider test usage failed");
                    }
                    json!({"ok": true, "model": model_ref.to_string()})
                }
                Err(error) => {
                    // The check-up showed people the provider's raw answer.
                    let raw = error.to_string();
                    tracing::info!(model = %model_ref, raw, "the model didn't answer the test");
                    let words = super::prompt_ops::humanize_turn_error(&raw);
                    json!({"ok": false, "model": model_ref.to_string(), "error": words})
                }
            };
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, result)) {
                out_tx.send(line).ok();
            }
        });
    }
}

/// Resolve an explicit `provider/model` route without a default-provider or
/// fallback-chain escape hatch. `/with` is an isolation boundary: a missing
/// key or bad provider fails before the turn starts.
pub(super) fn explicit_provider(
    cfg: &crate::domain::config::DeaconConfig,
    target: &str,
) -> Result<Arc<dyn ChatProvider>, String> {
    let (provider, model) = split_provider_model(cfg, target)
        .ok_or_else(|| format!("unknown configured provider/model route '{target}'"))?;
    ProviderRegistry::from_config(&cfg.providers)
        .provider_for(&ModelRef::new(provider, model))
        .map_err(|error| error.to_string())
}

pub(super) use local::{fetch_local_models, is_local_server, live_local_models};
use support::providers_models_map;
pub(super) use support::split_provider_model;

mod chatgpt;
mod local;
mod prices;
mod remove;
mod routes;
mod support;

#[cfg(test)]
#[path = "providers_ops_tests.rs"]
mod tests;

fn first_configured_model(spec: &crate::domain::config::ProviderSpec) -> Option<&str> {
    spec.models
        .iter()
        .map(String::as_str)
        .find(|model| !model.trim().is_empty())
}
