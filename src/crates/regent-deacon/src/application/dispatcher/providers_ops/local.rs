//! Servers you run (local Ollama, LM Studio, llama.cpp, vLLM, LiteLLM): what
//! each one reports, and `providers.local`, one row per kind whether or not it
//! is in config yet, so the App and the terminal can offer it and add it on
//! pick. Probed by the deacon, never the webview. `generation.local` is the same
//! for the ones that make pictures, clips and sound.

use super::Dispatcher;
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};
use crate::domain::entities::{RpcRequest, ok_response};
use regent_kernel::this_computer::{LOCALHOST, connect_patience};
use regent_providers::factory::openai_style_base;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;

/// A local server entry: a local kind, NOT a legacy `ollama` pointed at
/// ollama.com (that one is the hosted service with a curated catalog).
pub(crate) fn is_local_server(spec: &ProviderSpec) -> bool {
    spec.kind.is_local()
        && !spec
            .base_url
            .as_deref()
            .is_some_and(|u| u.contains("ollama.com"))
}

/// The models a server you run reports: Ollama's own tags, else the
/// OpenAI-style `/v1/models`. `None` when nothing answers (not running);
/// `Some(empty)` when it answers with nothing pulled or loaded. Short timeouts
/// so a stopped server never stalls Settings.
pub(crate) async fn fetch_local_models(kind: ProviderKind, base: &str) -> Option<Vec<String>> {
    let base = base.trim_end_matches('/');
    let (url, list, field) = if kind == ProviderKind::Ollama {
        let root = base.strip_suffix("/v1").unwrap_or(base);
        (format!("{root}/api/tags"), "models", "name")
    } else {
        (
            format!("{}/models", openai_style_base(kind, Some(base))?),
            "data",
            "id",
        )
    };
    let client = reqwest::Client::builder()
        .connect_timeout(connect_patience(&url))
        .resolve_to_addrs("localhost", &LOCALHOST)
        .timeout(Duration::from_secs(4))
        .build()
        .ok()?;
    let response = client.get(&url).send().await.ok()?;
    // Only this kind's API counts as running. Another program on the port
    // (Apache's 404 page on :8080, 2026-11-29) is not a server with no models.
    if !response.status().is_success() {
        return None;
    }
    let body: Value = response.json().await.ok()?;
    let models = body[list]
        .as_array()?
        .iter()
        .filter_map(|m| m[field].as_str().map(str::to_owned))
        .collect();
    Some(models)
}

/// The configured provider of `kind` (first by name) and the base URL to
/// probe: its `base_url`, else the kind's documented local port.
pub(super) fn target(cfg: &DeaconConfig, kind: ProviderKind) -> (Option<String>, String) {
    let mut names: Vec<&String> = cfg
        .providers
        .iter()
        .filter(|(_, s)| s.kind == kind && is_local_server(s))
        .map(|(name, _)| name)
        .collect();
    names.sort();
    let name = names.first().map(|n| (*n).clone());
    let base = name
        .as_ref()
        .and_then(|n| cfg.providers[n].base_url.clone())
        .unwrap_or_else(|| kind.openai_base_path().0.to_owned());
    (name, base)
}

/// Plain product name, how to start it, and how to get a model onto it.
fn words(kind: ProviderKind) -> (&'static str, &'static str, Option<&'static str>) {
    match kind {
        ProviderKind::Ollama => ("Ollama", "ollama serve", Some("ollama pull llama3.2")),
        ProviderKind::LmStudio => ("LM Studio", "lms server start", Some("lms load <model>")),
        ProviderKind::LlamaCpp => ("llama.cpp server", "llama-server -m <model.gguf>", None),
        ProviderKind::Vllm => ("vLLM", "vllm serve <model>", None),
        _ => ("LiteLLM proxy", "litellm --model <model>", None),
    }
}

/// What each configured server you run reports right now, by provider name
/// (one that does not answer offers nothing live). Shared by `providers.models`
/// and `model.list`, so the App and the terminal list the same models.
pub(crate) async fn live_local_models(cfg: &DeaconConfig) -> HashMap<String, Vec<String>> {
    let mine = cfg.providers.iter().filter(|(_, s)| is_local_server(s));
    // All at once: a menu waits for the slowest, not for each in turn.
    let asked: Vec<_> = mine
        .map(|(name, spec)| {
            let (name, kind) = (name.clone(), spec.kind);
            let usual = || kind.openai_base_path().0.to_owned();
            let base = spec.base_url.clone().unwrap_or_else(usual);
            tokio::spawn(async move { (name, fetch_local_models(kind, &base).await) })
        })
        .collect();
    let mut live = HashMap::new();
    for one in asked {
        if let Ok((name, models)) = one.await {
            live.insert(name, models.unwrap_or_default());
        }
    }
    live
}

/// One row per server you run, in menu order, probed concurrently.
pub(super) async fn local_servers(cfg: &DeaconConfig) -> Vec<Value> {
    let probes: Vec<_> = ProviderKind::ALL
        .into_iter()
        .filter(|k| k.is_local())
        .map(|kind| {
            let (provider, base) = target(cfg, kind);
            // The name a picker adds it under: never one already taken.
            let free = !cfg.providers.contains_key(kind.name());
            let add_as = if free {
                kind.name().to_owned()
            } else {
                format!("{}-local", kind.name())
            };
            tokio::spawn(async move {
                let models = fetch_local_models(kind, &base).await;
                let (name, start, load) = words(kind);
                json!({
                    "kind": kind.name(), "label": kind.label(), "name": name,
                    "provider": provider, "add_as": add_as, "base_url": base,
                    "running": models.is_some(), "models": models.unwrap_or_default(),
                    "start": start, "load": load,
                })
            })
        })
        .collect();
    let mut rows = Vec::new();
    for probe in probes {
        if let Ok(row) = probe.await {
            rows.push(row);
        }
    }
    rows
}

impl Dispatcher {
    /// `providers.local`: see the module docs. Detached, since it waits on the
    /// network and the read loop must not.
    pub(in crate::application::dispatcher) fn providers_local(&self, req: RpcRequest) {
        let cfg = self.config_snapshot().unwrap_or_default();
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let rows = local_servers(&cfg).await;
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, json!(rows))) {
                out_tx.send(line).ok();
            }
        });
    }

    /// `generation.local`: one row per picture, clip and sound server.
    pub(in crate::application::dispatcher) fn generation_local(&self, req: RpcRequest) {
        let cfg = self.config_snapshot().unwrap_or_default().generation;
        let (home, out_tx) = (self.config_home(), self.out_tx.clone());
        tokio::spawn(async move {
            let rows = regent_tools::infra::generation::local_servers(&cfg, home.as_deref()).await;
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, json!(rows))) {
                out_tx.send(line).ok();
            }
        });
    }
}

#[cfg(test)]
#[path = "tests/local.rs"]
mod tests;
