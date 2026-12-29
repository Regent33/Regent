//! `agents.*` handlers — named persistent agents (ADR-023).

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use serde_json::{Value, json};

impl Dispatcher {
    pub(super) fn agents_list(&self, req: RpcRequest) {
        let agents = self.sessions.agents_list();
        match agents.and_then(|agents| Ok((agents, self.sessions.agent_note_counts()?))) {
            Ok((agents, counts)) => {
                let items = agents.iter().map(|agent| {
                    let mut item = agent_json(agent);
                    let count = counts.iter().find(|(name, ..)| *name == agent.name);
                    let (kept, waiting) = count.map_or((0, 0), |(_, kept, waits)| (*kept, *waits));
                    item["notes"] = json!({ "kept": kept, "waiting": waiting });
                    item
                });
                self.send(ok_response(req.id, items.collect()));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn agents_show(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing name"));
            return;
        };
        match self.sessions.agents_show(name) {
            Ok(Some(a)) => self.send(ok_response(req.id, agent_json(&a))),
            Ok(None) => self.send(err_response(req.id, -32004, format!("no agent '{name}'"))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn agents_set(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing name"));
            return;
        };
        if name.trim().is_empty() || name.contains(char::is_whitespace) {
            self.send(err_response(
                req.id,
                -32602,
                "name must be a single non-empty word",
            ));
            return;
        }
        if let Err(why) = checked(&req.params) {
            self.send(err_response(req.id, -32602, why));
            return;
        }
        let get = |k: &str| req.params.get(k).and_then(|v| v.as_str());
        let description = get("description").unwrap_or("");
        let system_prompt = get("system_prompt").unwrap_or("");
        // Empty model/tools strings mean "unset" (inherit / full catalog).
        let model = get("model").filter(|s| !s.trim().is_empty());
        let tools = match req.params.get("tools") {
            Some(Value::Array(names)) => {
                let names: Vec<&str> = names.iter().filter_map(Value::as_str).collect();
                Some(names.join(","))
            }
            other => other.and_then(Value::as_str).map(str::to_owned),
        };
        let tools = tools.as_deref().filter(|s| !s.trim().is_empty());
        let switch = |key: &str| req.params.get(key).and_then(Value::as_bool);
        let (learns, reads_owner) = (switch("learns"), switch("reads_owner"));
        // What Regent knows about the owner is theirs to hand out.
        if reads_owner.is_some() && self.caller.is_agent() {
            let why = "only the owner may let an agent read what you know about them";
            self.send(err_response(req.id, -32602, why));
            return;
        }
        let set = self
            .sessions
            .agents_set(name, description, system_prompt, model, tools)
            .and_then(|()| self.sessions.agent_memory(name, learns, reads_owner));
        match set {
            Ok(()) => self.send(ok_response(req.id, json!({ "ok": true }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn agents_remove(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing name"));
            return;
        };
        match self.sessions.agents_remove(name) {
            Ok(removed) => self.send(ok_response(req.id, json!({ "removed": removed }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }
}

/// What `agents.set` takes.
const SET_FIELDS: &[&str] = &[
    "name",
    "description",
    "system_prompt",
    "model",
    "tools",
    "learns",
    "reads_owner",
];
/// Its switches; everything else is text.
const SWITCHES: &[&str] = &["learns", "reads_owner"];

/// Refuses, by name, a key `agents.set` doesn't take or a value of the wrong
/// type. A model that wrote `prompt` (the CLI's flag) or sent `tools` as
/// something else used to get an agent with no prompt or with every tool.
fn checked(params: &Value) -> Result<(), String> {
    let Some(fields) = params.as_object() else {
        return Err("params must be an object".to_owned());
    };
    for (key, value) in fields {
        if !SET_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "agents.set has no '{key}'; it takes {}",
                SET_FIELDS.join(", ")
            ));
        }
        let list = value
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string));
        let switch = SWITCHES.contains(&key.as_str());
        if switch && !value.is_boolean() {
            return Err(format!("'{key}' must be true or false"));
        }
        if !(switch || value.is_string() || value.is_null() || (key == "tools" && list)) {
            return Err(match key.as_str() {
                "tools" => "'tools' must be tool names: \"a,b\" or [\"a\", \"b\"]".to_owned(),
                _ => format!("'{key}' must be text"),
            });
        }
    }
    Ok(())
}

/// JSON shape for one named agent (the `agents.*` surface).
fn agent_json(a: &regent_store::AgentRow) -> serde_json::Value {
    json!({
        "name": a.name,
        "description": a.description,
        "system_prompt": a.system_prompt,
        "model": a.model,
        "tools": a.tools,
        "learns": a.learns,
        "reads_owner": a.reads_owner,
        "created_at": a.created_at,
        "updated_at": a.updated_at,
    })
}
