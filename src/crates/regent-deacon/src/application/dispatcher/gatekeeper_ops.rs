//! `gatekeeper.status` / `gatekeeper.set` — the Gatekeeper layer's settings
//! surface for the App and CLI (ADR-047). Owner-only writes (ADR-048): the
//! agent may read status, never set.
//!
//! `set` takes high-level edits and writes the WHOLE `gatekeeper:` section
//! through the same locked, validated `set_config_paths` gate as every config
//! write, so consent, URL and key-var rules can't be skipped here.

use super::Dispatcher;
use super::config_ops::set_config_with;
use super::providers_ops::fetch_local_models;
use crate::domain::admin_policy::Caller;
use crate::domain::config::DeaconConfig;
use crate::domain::config::{GatekeeperBackend, GatekeeperConfig, ProviderKind};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_gatekeeper::{BackendId, LOCAL_BASE, Mode, OPENROUTER_BASE, TYPESAFE_BASE};
use serde_json::{Value, json};
use std::path::Path;

const NO_CREDIT: &str = "Your account with this service has no credit left, so Regent decides \
     without it. Add credit there, choose a model on this computer, or turn this off.";

/// What the owner agrees to, shown before any mode but off. One text, served
/// here, so the App and the CLI can't drift apart.
pub const CONSENT_NOTICE: &str = "The Gatekeeper layer sends short, redacted text to Jev, \
TypeSafe's decision model, to settle quick questions (for example, which tools a turn needs). \
What leaves your machine: only the fields each decision lists, such as the start of your \
message, with keys and your home path masked. Never files, history or memory. \
Where it goes: the routes you choose (openrouter.ai, api.typesafe.ai). \
Cost: about $0.042 per million input tokens, capped by your daily budget. \
Retention: TypeSafe says it does not train on your data; standard accounts get no \
zero-retention promise. Shadow mode sends the same data as On but changes nothing. \
Turn it off any time with `regent gatekeeper off`, or set REGENT_GATEKEEPER=off.";

fn parse_backend(v: &Value) -> Result<BackendId, String> {
    serde_json::from_value(v.clone())
        .map_err(|_| "backend must be openrouter, typesafe or local".into())
}

/// `{backend, value}` → that backend in the chain, and the trimmed value.
fn target<'a>(
    next: &'a mut GatekeeperConfig,
    edit: &Value,
) -> Result<(&'a mut GatekeeperBackend, String), String> {
    let kind = parse_backend(edit.get("backend").unwrap_or(&Value::Null))?;
    let value = edit
        .get("value")
        .and_then(Value::as_str)
        .ok_or("missing value")?;
    let backend = next
        .backends
        .iter_mut()
        .find(|b| b.kind == kind)
        .ok_or("that backend is not in the chain — pick it as primary or standby first")?;
    Ok((backend, value.trim().to_owned()))
}

/// Applies `params` to the `gatekeeper:` section ON DISK, inside the config
/// lock. Built from a snapshot instead, a long-lived deacon (the App's) wrote
/// its stale section back over another's (the CLI's) and silently undid a
/// mode or consent the owner had just set.
pub(super) fn gatekeeper_edit(
    home: &Path,
    caller: Caller,
    params: &Value,
) -> Result<DeaconConfig, String> {
    set_config_with(home, caller, |current| {
        let current = current.ok_or("config.yaml does not parse; repair it first")?;
        let next = edited(&current.gatekeeper, params)?;
        let value = serde_json::to_value(&next).map_err(|e| e.to_string())?;
        Ok(vec![("gatekeeper".to_owned(), value)])
    })
    .map(|(_, config)| config)
}

/// Applies `params`' edits to `current`. Pure, so the rules are testable.
pub(super) fn edited(current: &GatekeeperConfig, p: &Value) -> Result<GatekeeperConfig, String> {
    let mut next = current.clone();
    if let Some(v) = p.get("mode") {
        next.mode = serde_json::from_value::<Mode>(v.clone())
            .map_err(|_| "mode must be off, shadow or on")?;
        // "On" means acting, also after an older build saved `shadow` here.
        if next.mode == Mode::On {
            next.decisions.turn_setup.mode = Mode::On;
        }
    }
    if let Some(v) = p.get("consent") {
        next.consent = v.as_bool().ok_or("consent must be true or false")?;
    }
    if let Some(v) = p.get("primary") {
        let primary = parse_backend(v)?;
        let standby = match p.get("standby") {
            Some(Value::String(s)) if s == "none" => None,
            Some(s) => Some(parse_backend(s)?),
            // A model on this computer means "nothing leaves it": an online
            // standby is only there when the owner names one.
            None if primary == BackendId::Local => None,
            // Not given: keep the standby — unless it is being promoted,
            // in which case the old primary steps down to standby (a swap).
            None => match (next.backends.first(), next.backends.get(1)) {
                (Some(old), Some(sb)) if sb.kind == primary => Some(old.kind),
                (_, sb) => sb.map(|b| b.kind),
            },
        };
        next = next.with_route(primary, standby)?;
    }
    if let Some(edit) = p.get("model") {
        let (backend, value) = target(&mut next, edit)?;
        backend.model = value;
    }
    if let Some(edit) = p.get("base_url") {
        let (backend, value) = target(&mut next, edit)?;
        backend.base_url = if value == "default" {
            String::new()
        } else {
            value
        };
    }
    if let Some(v) = p.get("turn_setup_calls") {
        let calls = v
            .as_bool()
            .ok_or("turn_setup_calls must be true or false")?;
        next.decisions.turn_setup.calls = calls;
    }
    if let Some(v) = p.get("daily_budget_usd") {
        next.daily_budget_usd = v.as_f64().ok_or("daily_budget_usd must be a number")?;
    }
    Ok(next)
}

/// The models the server on this computer has, as that route's options;
/// `running: false` when nothing answers there.
async fn with_installed_models(mut status: Value) -> Value {
    for route in status["backends"].as_array_mut().into_iter().flatten() {
        if route["kind"] != "local" {
            continue;
        }
        let own = route["base_url"].as_str().filter(|u| !u.is_empty());
        let base = own.unwrap_or(LOCAL_BASE).to_owned();
        // Any of these servers lists its models the way llama.cpp does.
        let models = fetch_local_models(ProviderKind::LlamaCpp, &base).await;
        route["running"] = json!(models.is_some());
        route["model_options"] = json!(models.unwrap_or_default());
    }
    status
}

impl Dispatcher {
    pub(super) fn gatekeeper_status(&self, req: RpcRequest) {
        let Some(runtime) = &self.gatekeeper else {
            self.send(err_response(
                req.id,
                -32000,
                "the Gatekeeper layer is not wired",
            ));
            return;
        };
        let live = runtime.gatekeeper().status();
        let cfg = runtime.config();
        let backends: Vec<Value> = cfg
            .backends
            .iter()
            .map(|b| {
                let now = live.backends.iter().find(|s| s.id == b.kind);
                let default = match b.kind {
                    BackendId::OpenRouter => OPENROUTER_BASE,
                    BackendId::TypeSafe => TYPESAFE_BASE,
                    BackendId::Local => LOCAL_BASE,
                };
                json!({
                    "kind": b.kind, "model": b.model, "api_key_env": b.api_key_env,
                    "base_url": b.base_url, "default_base_url": default,
                    "has_key": now.is_some_and(|s| s.has_key),
                    "model_options": crate::domain::config::model_options(b.kind),
                    "breaker": now.map(|s| s.breaker),
                })
            })
            .collect();
        let today = self
            .sessions
            .store_handle()
            .gatekeeper_stats_since(crate::infra::gatekeeper_ledger::local_midnight_epoch())
            .unwrap_or_default();
        let mut warnings = cfg.warnings();
        if today.no_credit {
            warnings.push(NO_CREDIT.into());
        }
        let body = json!({
                "mode": live.mode, "consent": live.consent, "kill_switch": live.kill_switch,
                "backends": backends,
                "decisions": cfg.decisions,
                "spent_today_usd": live.spent_today_usd, "daily_budget_usd": live.daily_budget_usd,
                "model_drift": live.model_drift,
                "today": {"decisions": today.decisions, "fallbacks": today.fallbacks,
                          "p50_ms": today.p50_ms, "p95_ms": today.p95_ms},
                "warnings": warnings,
                // A hand edit that fails validation runs the layer off; say why.
                "invalid": cfg.validate().err(),
                "consent_notice": CONSENT_NOTICE,
        });
        if !cfg.backends.iter().any(|b| b.kind == BackendId::Local) {
            return self.send(ok_response(req.id, body));
        }
        // Asking the local server what it has may take seconds when it is
        // stopped, and must not hold up the next request.
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let body = with_installed_models(body).await;
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, body)) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn gatekeeper_set(&self, req: RpcRequest) {
        let Ok(home) = std::env::var("REGENT_HOME") else {
            self.send(err_response(req.id, -32000, "REGENT_HOME is not set"));
            return;
        };
        match gatekeeper_edit(Path::new(&home), self.caller, &req.params) {
            Ok(config) => {
                let warnings = config.gatekeeper.warnings();
                self.apply_config(config);
                self.send(ok_response(
                    req.id,
                    json!({"ok": true, "warnings": warnings}),
                ));
            }
            Err(e) => self.send(err_response(req.id, -32602, e)),
        }
    }
}

#[cfg(test)]
#[path = "tests/gatekeeper_ops.rs"]
mod tests;
