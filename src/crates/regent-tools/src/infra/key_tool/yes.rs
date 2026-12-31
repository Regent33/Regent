//! Saving or deleting a key waits for a person, also in Auto mode (owner,
//! 2026-12-31: "with approval of course").

use super::catalog::PROTECTED;
use super::kept_back::{GONE, Given, given_key, known_by};
use super::{MANAGED, is_managed_key, is_owner_only_key, is_valid_key_name};
use crate::domain::entities::ToolContext;
use regent_kernel::tool_error_json;
use serde_json::Value;

/// Puts the key itself where the model gave its number, and asks. `Err` is the
/// reply instead of doing it.
pub(super) async fn asked(args: &mut Value, ctx: &ToolContext) -> Result<(), String> {
    let text = |key: &str| args[key].as_str().unwrap_or_default().trim().to_owned();
    let (name, value) = (text("name").to_uppercase(), text("value"));
    let saves = args["action"] == "set";
    // What is refused anyway asks nobody first.
    let refused = !is_valid_key_name(&name)
        || PROTECTED.contains(&name.as_str())
        || is_owner_only_key(&name)
        || !is_managed_key(&name)
        || saves && (value.is_empty() || value.contains(['\n', '\r', '\0']));
    if refused {
        return Ok(());
    }
    // After something from outside was read, the check before every tool has
    // asked about this very call already (`provenance::before`).
    let given = [args["name"].as_str(), args["value"].as_str()];
    let given: Vec<&str> = given.into_iter().flatten().collect();
    let was_asked = match saves {
        true => ctx.outside().asked_by(&given.join("\n")).is_some(),
        false => (ctx
            .outside()
            .asked_by(&format!("delete {}", given.join("\n"))))
        .is_some(),
    };
    let mut key = value;
    if saves {
        match given_key(&key) {
            Given::Kept(real) => key = real,
            Given::Gone => return Err(tool_error_json(GONE)),
            Given::Plain => regent_kernel::hide_token(&key),
        }
        args["value"] = key.clone().into();
    }
    if was_asked {
        return Ok(());
    }
    let label = MANAGED.iter().find(|(var, _)| *var == name);
    let label = label.map_or(name.as_str(), |(_, label)| label);
    let (card, reason) = match saves {
        true => (
            format!("Save your {label}\n{name}: {}", known_by(&key)),
            "It stays on this computer, and Regent uses it for this service. One that was there \
             before is replaced.",
        ),
        false => (
            format!("Delete your {label}\n{name}"),
            "What uses it stops working.",
        ),
    };
    let answer = ctx.ask_person("manage_keys", &card, reason).await;
    match answer.denied() {
        true => Err(tool_error_json(
            answer.feedback().unwrap_or("Not done: the user said no."),
        )),
        false => Ok(()),
    }
}

#[cfg(test)]
#[path = "tests/yes.rs"]
mod tests;
