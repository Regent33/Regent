//! `keys.migrations` / `keys.move` — keys stored under a generic var that a
//! provider used to fall back to. A key now goes only to the host it was issued
//! for (A5), so a provider whose own slot is empty while a generic one is set
//! would stop working. This lists those pairs (var names only, never values)
//! and moves one on the owner's click; nothing moves on its own.

use super::Dispatcher;
use super::config_write::set_config_paths;
use super::key_migration_list::migrations;
use super::key_migration_list::{Env, SPEECH_KEY, slots_set};
use crate::domain::config::DeaconConfig;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_tools::{remove_env_var, upsert_env_var};
use serde_json::json;
use std::path::Path;

/// Does something still read `from` after a move: a provider bound to it in
/// config (other than `rebound`, which just stopped), or a custom speech
/// endpoint (whose own var it is)?
fn still_bound(cfg: &DeaconConfig, from: &str, rebound: Option<&str>) -> bool {
    let bound = cfg
        .providers
        .iter()
        .any(|(name, s)| Some(name.as_str()) != rebound && s.api_key_env.trim() == from);
    let custom_speech = from == SPEECH_KEY
        && [&cfg.speech.asr.provider, &cfg.speech.tts.provider]
            .iter()
            .any(|id| {
                let id = id.trim().to_lowercase();
                regent_speech::catalog::find(&id).is_none_or(|p| p.key_var == Some(SPEECH_KEY))
            });
    bound || custom_speech
}

/// Move one listed pair. `set` writes `to`, `unset` removes `from`; both are
/// the locked writers in production; `rebind(provider, var)` is the validated
/// config write for a shared key. The key bytes only ever pass from `env` to
/// `set`, and never over a value `to` already holds. `Err` is
/// `(JSON-RPC code, message)`; messages carry var names only.
pub(super) fn move_key(
    cfg: &DeaconConfig,
    (from, to): (&str, &str),
    env: Env,
    set: &mut dyn FnMut(&str, &str) -> Result<(), String>,
    unset: &mut dyn FnMut(&str) -> Result<bool, String>,
    rebind: &mut dyn FnMut(&str, &str) -> Result<(), String>,
) -> Result<bool, (i32, String)> {
    let Some(pending) = migrations(cfg, env)
        .into_iter()
        .find(|m| m.from == from && m.to == to)
    else {
        return Err((-32602, format!("{from} -> {to} is not a pending key move")));
    };
    let value = env(from).unwrap_or_default();
    let copied = !slots_set(env, to);
    if copied {
        set(to, value.trim()).map_err(|_| (-32000, format!("could not write {to}")))?;
    }
    // `from` goes only when its value now sits in `to`: never the only copy
    // of a key `to` did not take (critic K1).
    let duplicate = copied || env(to).is_some_and(|held| held.trim() == value.trim());
    if pending.rebind {
        rebind(&pending.provider, to).map_err(|_| {
            (
                -32000,
                format!("could not point {} at {to}", pending.provider),
            )
        })?;
    }
    // Entries computed from the pre-move config still list the one just moved.
    let others_wait = migrations(cfg, env)
        .iter()
        .any(|m| m.from == from && !(m.provider == pending.provider && m.to == to));
    let rebound = pending.rebind.then_some(pending.provider.as_str());
    if !duplicate || still_bound(cfg, from, rebound) || others_wait {
        return Ok(false);
    }
    unset(from).map_err(|_| {
        (
            -32000,
            format!("moved to {to}, but could not remove {from}"),
        )
    })
}

impl Dispatcher {
    /// `keys.migrations {}` -> `[{from, to, provider, reason, rebind}]`, names only.
    pub(super) fn keys_migrations(&self, req: RpcRequest) {
        let cfg = self.config_snapshot().unwrap_or_default();
        let list = migrations(&cfg, &|v| std::env::var(v).ok());
        self.send(ok_response(req.id, json!(list)));
    }

    /// `keys.move {from, to}` -> `{moved, removed_from}`; only a pair in
    /// `keys.migrations` is accepted, so this cannot copy an arbitrary var.
    pub(super) fn keys_move(&self, req: RpcRequest) {
        let get = |k: &str| req.params.get(k).and_then(|v| v.as_str()).map(str::trim);
        let (Some(from), Some(to)) = (get("from"), get("to")) else {
            self.send(err_response(req.id, -32602, "missing from or to"));
            return;
        };
        let cfg = self.config_snapshot().unwrap_or_default();
        let env = |v: &str| std::env::var(v).ok();
        let mut rewritten = None;
        let mut rebind = |provider: &str, var: &str| {
            let home = std::env::var("REGENT_HOME").map_err(|_| "REGENT_HOME is not set")?;
            let edit = [(format!("providers.{provider}.api_key_env"), json!(var))];
            rewritten = Some(set_config_paths(Path::new(&home), &edit)?.1);
            Ok(())
        };
        match move_key(
            &cfg,
            (from, to),
            &env,
            &mut upsert_env_var,
            &mut remove_env_var,
            &mut rebind,
        ) {
            Ok(removed_from) => {
                match rewritten {
                    Some(config) => self.apply_config(config),
                    None => self.reapply_config(),
                }
                let result = json!({ "moved": true, "removed_from": removed_from });
                self.send(ok_response(req.id, result));
            }
            Err((code, message)) => self.send(err_response(req.id, code, message)),
        }
    }
}

#[cfg(test)]
#[path = "tests/key_migration_bound.rs"]
mod bound_tests;
#[cfg(test)]
#[path = "tests/key_migration_hosts.rs"]
mod hosts_tests;
#[cfg(test)]
#[path = "tests/key_migration.rs"]
mod tests;
