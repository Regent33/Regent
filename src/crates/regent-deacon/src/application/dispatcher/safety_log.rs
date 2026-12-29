//! What was changed, by whom: one line in the log for each command that changes
//! what Regent may do or knows. Only the setting's or the key's name is
//! written, never what it was set to.

use super::Dispatcher;
use crate::domain::admin_policy::Caller;
use crate::domain::entities::{RpcRequest, ok_response};
use regent_tools::SAFETY;
use serde_json::{Value, json};

/// Commands of these kinds are noted, unless they only read.
const KINDS: &[&str] = &[
    "agents",
    "config",
    "cron",
    "env",
    "gatekeeper",
    "gateway",
    "import",
    "keys",
    "mcp",
    "memory",
    "model",
    "persona",
    "plan",
    "plans",
    "profile",
    "sandbox",
    "skills",
];
const READS: &[&str] = &[
    "bench",
    "check",
    "estimate",
    "get",
    "graph",
    "ledger",
    "list",
    "migrations",
    "notes",
    "pending",
    "report",
    "show",
    "status",
    "test",
    "usage",
    "view",
    "why",
];
/// Of the other kinds, only these.
const ALSO: &[&str] = &[
    "artifacts.delete",
    "create.delete",
    "git.commit",
    "git.push",
    "session.delete",
    "voice.anywhere_set",
    "voice.live_set",
    "workspace.set",
];
/// What the thing is called, whichever of these the command has.
const NAMES: &[&str] = &[
    "path", "name", "agent", "server", "provider", "preset", "id",
];
/// An error of the App is a few lines; more is a stack nobody reads.
const MOST: usize = 600;

fn noted(method: &str) -> bool {
    let (kind, what) = method.split_once('.').unwrap_or((method, ""));
    ALSO.contains(&method) || KINDS.contains(&kind) && !READS.contains(&what)
}

fn about(params: &Value) -> String {
    let named = NAMES.iter().find_map(|name| params.get(*name)?.as_str());
    named.unwrap_or_default().chars().take(80).collect()
}

impl Dispatcher {
    pub(super) fn note_change(&self, req: &RpcRequest) {
        if noted(&req.method) {
            let by = match self.caller {
                Caller::Owner => "the owner",
                Caller::Agent { .. } => "Regent",
            };
            let (command, about) = (req.method.as_str(), about(&req.params));
            tracing::info!(target: SAFETY, command, about, by, "change");
        }
    }

    /// `logs.note { place, message, kind? }`: something went wrong in the App
    /// itself, or, with the kind `note`, is worth knowing afterwards.
    pub(super) fn logs_note(&self, req: RpcRequest) {
        let word = |name: &str| {
            let text = req.params.get(name).and_then(Value::as_str);
            text.unwrap_or_default()
                .chars()
                .take(MOST)
                .collect::<String>()
        };
        let (place, message) = (word("place"), word("message"));
        let message = message.replace('\n', " | ");
        match word("kind").as_str() {
            "note" => tracing::info!(target: "regent::app", place, "{message}"),
            _ => tracing::error!(target: "regent::app", place, "{message}"),
        }
        self.send(ok_response(req.id, json!({"ok": true})));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_changes_something_is_noted_and_what_reads_is_not() {
        for method in [
            "config.set",
            "env.set",
            "env.unset",
            "mcp.add",
            "memory.approve",
            "gateway.set",
            "sandbox.allow",
            "agents.create",
            "git.push",
            "session.delete",
        ] {
            assert!(noted(method), "{method}");
        }
        for method in [
            "config.get",
            "env.list",
            "mcp.list",
            "prompt.submit",
            "session.list",
        ] {
            assert!(!noted(method), "{method}");
        }
    }

    #[test]
    fn the_name_is_written_and_never_the_value() {
        let params = json!({"path": "tools.auto_approve", "value": "sk-1"});
        assert_eq!(about(&params), "tools.auto_approve");
        assert_eq!(
            about(&json!({"name": "OPENAI_API_KEY", "value": "sk-1"})),
            "OPENAI_API_KEY"
        );
        assert_eq!(about(&json!({"value": "sk-1"})), "");
    }
}
