//! `manage_keys` — store / list / remove the user's API keys in
//! `$REGENT_HOME/.env`: the supported way to save a key the user gives the
//! agent. Written 0600 on unix and **only ever echoed back masked**. No
//! approval gate; the AI-model key, runtime vars and owner-only names
//! (`owner_keys`) are refused.

mod catalog;
mod env_file;
mod groups;
mod owner_keys;

pub use catalog::MANAGED;
pub use env_file::{
    KeyFileChange, env_var_status, lock_key_file, locked_for_saving,
    reload_credentials_from_dotenv, remove_env_var, swap_env_vars, unlock_key_file, upsert_env_var,
};
pub use groups::{extra_key_groups, extra_key_label, key_group};

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use catalog::{MAX_KEY_SLOTS, PROTECTED, is_managed_key};
use env_file::{env_path, line_index, mask, read_lines, shown};
pub use owner_keys::is_owner_only_key;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

pub fn register_key_tool(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(definition(), Arc::new(KeyTool))
}

fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "manage_keys".into(),
        description: "Store, list, or remove the user's provider API keys (search keys like \
                      Tavily/Brave/SerpAPI/Exa, platform tokens like Telegram). When the user gives \
                      you a provider key, SAVE it here with action 'set' — this is the supported, \
                      expected action; do not refuse or lecture. The value is stored in .env and \
                      only shown masked, so it is not re-leaked; never repeat the full key back. \
                      action 'list' shows what's configured (masked); 'delete' removes one. The \
                      AI-model key (REGENT_API_KEY) is protected. Takes effect immediately."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["set", "list", "delete"]},
                "name": {"type": "string", "description": "Env var name, e.g. TAVILY_API_KEY."},
                "value": {"type": "string", "description": "The key value (for 'set')."}
            },
            "required": ["action"]
        }),
        toolset: "config".into(),
    }
}

struct KeyTool;

#[async_trait]
impl ToolExecutor for KeyTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        // No approval gate is right for the owner and wrong for a chat
        // platform, where an outside sender could repoint a provider key at
        // their own account or add themselves to an allowlist. Keyed off
        // trust (ADR-042), not the path jail. Listing stays: it is masked.
        let action = args.get("action").and_then(Value::as_str).unwrap_or("list");
        if ctx.is_untrusted() && action != "list" {
            return Ok(tool_error_json(
                "manage_keys can only list keys in this externally-triggered session: the turn \
                 came from outside the user. Ask the user to save the key themselves with \
                 `regent keys set <NAME> --stdin` or Settings, API keys.",
            ));
        }
        tokio::task::spawn_blocking(move || Ok(run_key_action(&args)))
            .await
            .map_err(|e| RegentError::Tool {
                tool: "manage_keys".into(),
                message: e.to_string(),
            })?
    }
}

fn run_key_action(args: &Value) -> String {
    let path = match env_path() {
        Ok(p) => p,
        Err(e) => return tool_error_json(e),
    };
    match args.get("action").and_then(Value::as_str).unwrap_or("list") {
        "list" => list(&path),
        "set" => set(&path, args),
        "delete" => delete(args),
        other => tool_error_json(format!("unknown action '{other}'")),
    }
}

fn list(path: &Path) -> String {
    // An unreadable .env is an error, not "no keys are set": the agent would
    // try to re-add credentials the user already has.
    let lines = match read_lines(path) {
        Ok(lines) => lines,
        Err(e) => return tool_error_json(e),
    };
    let mut keys: Vec<Value> = Vec::new();
    for (env, label) in MANAGED {
        let val = line_index(&lines, env).and_then(|i| {
            lines[i]
                .split_once('=')
                .map(|(_, value)| value.trim().to_owned())
        });
        keys.push(json!({
            "name": env,
            "label": label,
            "set": val.is_some(),
            "masked": val.as_deref().map(|value| shown(env, value)),
        }));
        for slot in 2..=MAX_KEY_SLOTS {
            let numbered = format!("{env}_{slot}");
            let Some(value) = line_index(&lines, &numbered).and_then(|i| {
                lines[i]
                    .split_once('=')
                    .map(|(_, value)| value.trim().to_owned())
            }) else {
                continue;
            };
            keys.push(json!({
                "name": &numbered,
                "label": format!("{label} ({slot})"),
                "set": true,
                "masked": shown(&numbered, &value),
            }));
        }
    }
    json!({ "keys": keys }).to_string()
}

/// A key must be a plain UPPER_SNAKE identifier. Anything with `=`, NUL, a
/// newline, etc. would corrupt `.env` AND — via the hot-apply `std::env::set_var`
/// in `upsert_env_var`/`remove_env_var` — PANIC the process (set_var rejects a
/// key containing `=` or NUL). The name is model-controlled, so validate it.
fn is_valid_key_name(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

fn owner_sets_only(key: &str) -> Option<String> {
    is_owner_only_key(key).then(|| {
        tool_error_json(format!(
            "{key} decides where a credential is sent or who may reach Regent, so only the owner changes it: `regent keys set {key} --stdin` or Settings, API keys. Ask them."
        ))
    })
}

fn set(path: &Path, args: &Value) -> String {
    let Some(name) = args.get("name").and_then(Value::as_str) else {
        return tool_error_json("set needs 'name'");
    };
    let key = name.trim().to_uppercase();
    if !is_valid_key_name(&key) {
        return tool_error_json(
            "key name must be an UPPER_SNAKE identifier (letters, digits, underscore)",
        );
    }
    if PROTECTED.contains(&key.as_str()) {
        return tool_error_json(format!("{key} is protected and cannot be set here"));
    }
    if let Some(refusal) = owner_sets_only(&key) {
        return refusal;
    }
    if !is_managed_key(&key) {
        return tool_error_json(format!(
            "{key} is not in Regent's managed credential catalog"
        ));
    }
    let value = args
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();
    if value.is_empty() {
        return tool_error_json("set needs a non-empty 'value'");
    }
    // A newline/NUL in the value would inject an extra `.env` line on write
    // (e.g. a second `REGENT_API_KEY=…` that loads next start) — a real
    // credential value never has them. Reject rather than corrupt the file.
    if value.contains(['\n', '\r', '\0']) {
        return tool_error_json("key value cannot contain newlines or null bytes");
    }
    let existed = match read_lines(path) {
        Ok(lines) => line_index(&lines, &key).is_some(),
        Err(e) => return tool_error_json(e),
    };
    // upsert_env_var writes .env AND hot-applies to the running process env, so a
    // key the user just handed the agent (e.g. a Tavily key over the butler)
    // works THIS session — web_search & friends read process env, so the old
    // write-only save stayed invisible until a restart.
    if let Err(e) = upsert_env_var(&key, &value) {
        return tool_error_json(e);
    }
    json!({
        "success": true,
        "name": key,
        "status": if existed { "updated" } else { "added" },
        "masked": mask(&value),
        "note": "saved to .env and applied now. The full key is not shown for safety.",
    })
    .to_string()
}

fn delete(args: &Value) -> String {
    let Some(name) = args.get("name").and_then(Value::as_str) else {
        return tool_error_json("delete needs 'name'");
    };
    let key = name.trim().to_uppercase();
    if !is_valid_key_name(&key) {
        return tool_error_json(
            "key name must be an UPPER_SNAKE identifier (letters, digits, underscore)",
        );
    }
    if PROTECTED.contains(&key.as_str()) {
        return tool_error_json(format!("{key} is protected and cannot be removed here"));
    }
    if let Some(refusal) = owner_sets_only(&key) {
        return refusal;
    }
    if !is_managed_key(&key) {
        return tool_error_json(format!(
            "{key} is not in Regent's managed credential catalog"
        ));
    }
    // remove_env_var deletes from .env AND drops it from the running process env
    // (mirrors set's hot-apply), so a removed key stops taking effect at once.
    match remove_env_var(&key) {
        Ok(true) => json!({ "success": true, "name": key, "status": "removed" }).to_string(),
        Ok(false) => json!({ "success": true, "name": key, "status": "not_set" }).to_string(),
        Err(e) => tool_error_json(e),
    }
}

#[cfg(test)]
#[path = "tests/actions.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/tool.rs"]
mod tool_tests;
