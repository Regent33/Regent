//! What the agent may know of connectors: which are connected, and which could
//! be and what that takes. No address, no command, no key; connecting one takes
//! the owner's yes (`connect_for_them`). He could only say "I can't see that" (2026-12-28).
use super::presets;
use regent_tools::infra::connectors::{self, Settings};
use serde_json::{Value, json};
use std::path::Path;

/// What a service needs from the owner before it can be connected.
fn needs(preset: &Value) -> &'static str {
    match preset["status"].as_str() {
        Some("available") if preset["takesKey"] == "needed" => {
            "the key of the user's account there"
        }
        Some("available") => "nothing",
        Some("authorization_required") if preset["registeredClient"] == true => {
            "an OAuth client of the user's own, then a sign-in"
        }
        Some("authorization_required") => "a sign-in",
        _ => "a program on this computer or a key",
    }
}

/// All of it, or only what is about the service `asked` for.
pub(super) fn known(home: &Path, cfg: &Settings, asked: Option<&str>) -> Value {
    let asked = asked.map(str::to_lowercase).filter(|a| !a.is_empty());
    let meant = |name: &str| {
        let name = name.to_lowercase();
        asked
            .as_deref()
            .is_none_or(|a| name.contains(a) || a.contains(&name))
    };
    let servers = cfg.servers.iter().filter(|(name, _)| meant(name));
    let connected: Vec<Value> = servers
        .map(|(name, s)| {
            let tools = connectors::names(home, name, s).filter(|_| s.enabled);
            let works = tools.is_some();
            // Told that all thirteen of them work, he promised a building with
            // the one that was switched on (owner, 2026-12-29).
            let (on, off): (Vec<_>, Vec<_>) =
                (tools.unwrap_or_default().into_iter()).partition(|tool| s.allows(tool));
            let mut said = json!({"name": name, "works": works, "tools": on});
            if !off.is_empty() {
                said["switched_off"] = json!(off);
            }
            said
        })
        .collect();
    let presets = presets::catalog();
    let could: Vec<&Value> = presets
        .iter()
        .filter(|p| {
            ["label", "id"]
                .iter()
                .any(|k| p[*k].as_str().is_some_and(meant))
        })
        .collect();
    let could = match asked {
        // One line for each kind: the names of all are long enough.
        None => could.iter().fold(json!({}), |mut all, preset| {
            let of_kind = &mut all[format!("needs {}", needs(preset))];
            match of_kind.as_array_mut() {
                Some(names) => names.push(preset["label"].clone()),
                None => *of_kind = json!([preset["label"]]),
            }
            all
        }),
        Some(_) => could
            .iter()
            .map(|p| json!({"name": p["label"], "needs": needs(p), "hint": p["hint"]}))
            .collect(),
    };
    json!({
        "connected": connected,
        "could_be_connected": could,
        "how": "To connect one when they want it: connectors.add{name}, with key when they gave one. \
                They see a card and say yes. Or they do it in the App under Settings, Connectors, or \
                in a terminal with `regent mcp add <name> --preset <id>`. A connected \
                one's tools are called <name>__<tool>: load them with load_tools. What is \
                switched_off the user ticks in that connector's list there; they never have to \
                type a name. Until then the \
                website may do, in the browser they are signed in to, if they want that.",
    })
}
