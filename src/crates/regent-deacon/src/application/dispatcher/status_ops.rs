//! Introspection handlers: `status.get`, `insights.get`, `config.get`, and the
//! tool catalog listing.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use serde_json::json;

impl Dispatcher {
    /// Aggregate health/state snapshot for `regent status`: active model, live
    /// in-memory sessions, and a cron summary (jobs, enabled, soonest run).
    pub(super) async fn status_get(&self, req: RpcRequest) {
        let active_sessions = self.sessions.active_sessions().await;
        let model = self.sessions.model();
        let cron = match &self.cron_repo {
            Some(repo) => match repo.load() {
                Ok(jobs) => {
                    let enabled = jobs.iter().filter(|j| j.enabled).count();
                    // next_run_at is f64 (not Ord) → fold with f64::min.
                    let next_run_at = jobs
                        .iter()
                        .filter(|j| j.enabled)
                        .map(|j| j.next_run_at)
                        .fold(None::<f64>, |acc, t| Some(acc.map_or(t, |a| a.min(t))));
                    json!({"jobs": jobs.len(), "enabled": enabled, "next_run_at": next_run_at})
                }
                Err(_) => json!(null),
            },
            None => json!(null),
        };
        // Browser control is opt-in and attaches SILENTLY when unset, so a
        // model with no browser tools improvises — shelling out to a
        // `playwright` CLI that isn't there and reporting "No playwright".
        // Surfacing the switch here is what makes the capability discoverable
        // instead of looking broken.
        let browser = match std::env::var(regent_tools::BROWSER_MCP_ENV) {
            Ok(url) if !url.trim().is_empty() => json!({"enabled": true, "url": url}),
            _ => json!({
                "enabled": false,
                // localhost, NOT 127.0.0.1: the Playwright MCP server binds
                // IPv6 loopback, so the v4 literal never reaches it.
                "hint": "browser control is off — run `npx @playwright/mcp@0.0.88 --port 8931`, \
                         then pipe that URL to `regent keys set REGENT_BROWSER_MCP_URL --stdin`",
            }),
        };
        self.send(ok_response(
            req.id,
            json!({
                "model": model,
                "active_sessions": active_sessions,
                "home": self.config_home(),
                "cron": cron,
                "browser": browser,
            }),
        ));
    }

    /// Aggregate usage rollup across every session + the turns ledger.
    pub(super) fn insights_get(&self, req: RpcRequest) {
        match self.sessions.insights() {
            Ok(r) => self.send(ok_response(
                req.id,
                json!({
                    "sessions": r.sessions,
                    "turns": r.turns,
                    "turns_ok": r.turns_ok,
                    "input_tokens": r.input_tokens,
                    "output_tokens": r.output_tokens,
                    "api_calls": r.api_calls,
                    "unreported_usage_calls": r.unreported_usage_calls,
                    "legacy_usage_unverified": r.legacy_usage_unverified,
                    "messages": r.messages,
                }),
            )),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn config_get(&self, req: RpcRequest) {
        match self.config_snapshot() {
            Some(cfg) => match serde_json::to_value(cfg) {
                Ok(mut v) => {
                    // The HTTP bearer token is a credential living in config;
                    // the agent's copy would ride into the transcript.
                    if self.caller.is_agent()
                        && let Some(token) = v.pointer_mut("/http/token")
                        && token.as_str().is_some_and(|t| !t.is_empty())
                    {
                        *token = serde_json::Value::from("****");
                    }
                    self.send(ok_response(req.id, v));
                }
                Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
            },
            None => self.send(err_response(req.id, -32000, "config not wired")),
        }
    }

    /// Lists the core tool catalog with each tool's enabled state (a tool is
    /// disabled when its name is in config `tools.disabled`). With `for:
    /// "agents"`, only what an agent on the board can be given.
    pub(super) async fn tools_list(&self, req: RpcRequest) {
        // The FULL session catalog (core + memory/skills/kanban/persona/keys/
        // delegate/message/regent/browser/…), not just the bare core set — so
        // `regent tools list` and the welcome panel show everything the agent has.
        let listed = match req.params["for"] == "agents" {
            true => Ok(regent_tools::application::registry::core_catalog().definitions()),
            false => self.sessions.list_tool_definitions().await,
        };
        let defs = match listed {
            Ok(defs) => defs,
            Err(e) => {
                self.send(err_response(req.id, -32000, e.to_string()));
                return;
            }
        };
        let disabled = self
            .config_snapshot()
            .map(|c| c.tools.disabled)
            .unwrap_or_default();
        let items: Vec<_> = defs
            .iter()
            .map(|d| {
                json!({
                    "name": d.name, "description": d.description, "toolset": d.toolset,
                    "enabled": !disabled.iter().any(|n| n == &d.name),
                })
            })
            .collect();
        self.send(ok_response(req.id, json!(items)));
    }
}
