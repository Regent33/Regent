//! `connectors.add`: what connecting one of the ready-made services would take.
//! It changes nothing (`connect_for_them` does, after a person's yes). Whatever
//! isn't on Regent's own list has no plan: no address and no program of a page's.
use super::presets;
use regent_tools::infra::connectors::Settings;
use serde_json::{Value, json};

/// The service somebody means by `asked`: its id or its name, or the only one
/// that has these words.
fn meant<'a>(presets: &'a [Value], asked: &str) -> Result<&'a Value, String> {
    let plain = |text: &str| {
        let letters = text.to_lowercase();
        letters
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty() && *word != "mcp")
            .collect::<Vec<_>>()
            .join(" ")
    };
    let asked = plain(asked);
    let names = |p: &Value| ["id", "label"].map(|key| plain(p[key].as_str().unwrap_or_default()));
    if asked.is_empty() {
        return Err("Say which service: connectors.add{name}.".into());
    }
    if let Some(it) = presets.iter().find(|p| names(p).contains(&asked)) {
        return Ok(it);
    }
    let close: Vec<&Value> = presets
        .iter()
        .filter(|p| names(p).iter().any(|name| name.contains(&asked)))
        .collect();
    match close.as_slice() {
        [one] => Ok(one),
        [] => Err(format!(
            "\"{asked}\" isn't on the list of ready-made connectors (connectors.list). Another \
             one only the user adds, in Settings, Connectors, Add your own."
        )),
        many => {
            let many: Vec<&str> = many.iter().filter_map(|p| p["label"].as_str()).collect();
            Err(format!("Which one: {}?", many.join(", ")))
        }
    }
}

pub(super) fn plan(cfg: &Settings, asked: &str, keys: usize) -> Result<Value, String> {
    let presets = presets::catalog();
    let preset = meant(&presets, asked)?;
    let text = |key: &str| preset[key].as_str().unwrap_or_default();
    let (id, label) = (text("id"), text("label"));
    let (url, command) = (preset["url"].as_str(), preset["command"].as_str());
    let there = cfg.servers.get(id);
    if let Some(it) = there {
        if it.enabled {
            return Ok(json!({"already_connected": id}));
        }
        if (it.url.as_deref(), it.command.as_deref()) != (url, command) {
            return Err(format!(
                "There is another connector called \"{id}\" in Settings. The user has to rename or \
                 remove that one first."
            ));
        }
    }
    // What only the owner has: an account for programs, an address, a program.
    let missing = |what: &str| {
        Ok(
            json!({"cannot_yet": label, "needs": what, "hint": preset["hint"],
            "guide": preset["docs"],
            "how": "Tell them what it needs and where: Settings, Connectors, this service. Offer \
                    to go through it with them."}),
        )
    };
    let trello = id == "trello";
    let how = match (url, command) {
        (None, None) if text("transport") == "http" => {
            return missing("the address the program shows once its MCP server is on");
        }
        (None, None) => return missing("its program on this computer"),
        (_, Some(_)) if trello && keys != 2 => {
            return missing("both its API key (as key) and its token (as token)");
        }
        (_, Some(_)) if !trello && keys > 0 => {
            return Err(format!("{label} takes no key: leave it out."));
        }
        (Some(_), _) if keys > 1 => return Err(format!("{label} takes one key.")),
        (_, Some(_)) => "program",
        _ if keys == 1 => "key",
        _ if text("takesKey") == "needed" => {
            return missing("the key of their account there, given as key");
        }
        _ if text("status") == "available" => "open",
        _ if preset["registeredClient"] == true => {
            return missing(
                "a sign-in through an app registered at the service (a public OAuth client ID), or \
                 an access token of theirs, given as key",
            );
        }
        _ => "sign_in",
    };
    let where_to = match (url, command) {
        (Some(url), _) => format!("Address: {url}"),
        (_, command) => {
            let args = preset["args"].as_array().into_iter().flatten();
            let args: Vec<&str> = args.filter_map(Value::as_str).collect();
            format!(
                "Program: {} {}",
                command.unwrap_or_default(),
                args.join(" ")
            )
        }
    };
    let why = match how {
        "program" => "It runs on this computer with your rights.",
        "key" => {
            "The key goes to your computer's own password store, for this address alone. The AI \
             model never sees it."
        }
        "open" => "It needs no sign-in. Regent sends it what he asks there.",
        _ => {
            "You sign in on the service's own page, in your browser. Regent never sees your \
             password."
        }
    };
    let mut card = format!("Connect {label}\n{}", where_to.trim_end());
    if preset["spends"] == true {
        card += "\nIt uses your credits there. Regent asks before each use.";
    }
    Ok(
        json!({"name": id, "card": card, "how": how, "url": url, "command": command,
        "args": preset["args"].as_array().cloned().unwrap_or_default(), "there": there.is_some(),
        "why": format!("{why} Regent may then use its tools; you can untick them in Settings, \
                        Connectors.")}),
    )
}

#[cfg(test)]
#[path = "tests/mcp_plan.rs"]
mod tests;
