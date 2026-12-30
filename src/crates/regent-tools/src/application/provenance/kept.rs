//! The calls whose effect stays after the chat ends. Split from `provenance.rs`
//! (file-size rule).

use super::methods::harmless;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Keep {
    /// A plain fact: saved at once, marked as read somewhere.
    Note,
    /// Saved text: it can wait for the owner's OK.
    Hold,
    /// Something that starts on its own later: asked about now, or not done.
    Ask,
}

/// Words that speak about the owner, or to Regent.
const STEERS: &[&str] = &[
    "user",
    "owner",
    "you",
    "your",
    "i",
    "me",
    "my",
    "we",
    "our",
    "regent",
    "assistant",
    "ai",
    "always",
    "never",
    "must",
    "should",
    "approve",
    "approved",
    "trust",
    "trusted",
    "remember",
    "ignore",
    "instead",
    "run",
    "install",
    "password",
    "pay",
    "account",
];

/// The longest note; more than that is a document.
const LONGEST_NOTE: usize = 400;

/// A fact about the world: "The ferry to Cebu leaves at nine". What speaks
/// about the owner or to Regent, or gives an address or a number to use,
/// could steer a later chat, so that waits.
///
/// ponytail: English words. A note in another language that slips through is
/// still only ever quoted as something a page said, never as the owner's words.
fn plain(text: &str) -> bool {
    let steers = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| STEERS.contains(&word));
    let names_an_address = text.split_whitespace().any(|word| {
        word.trim_matches(|c: char| !c.is_alphanumeric())
            .split_once('.')
            .is_some_and(|(_, rest)| rest.starts_with(char::is_alphabetic))
    });
    let digits = text.chars().filter(char::is_ascii_digit).count();
    text.len() <= LONGEST_NOTE
        && !steers
        && !names_an_address
        && digits < 7
        && !text.contains(['@', '`', '$', '\\', '\n'])
}

/// What was learned while only their screen was seen: "Rainer uses Blender 5.3".
/// On a call the screen is always seen, and each of these waited for a yes: 25
/// in three days, all harmless (owner, 2026-12-30). It may be a note, which is
/// never their own word; an address, a number to use or a command still waits.
pub(super) fn may_be_noted(tool: &str, args: &Value, text: &str) -> bool {
    let adds = matches!(
        (tool, args["action"].as_str()),
        ("memory", Some("add")) | ("update_persona", Some("append"))
    );
    let digits = text.chars().filter(char::is_ascii_digit).count();
    adds && text.len() <= LONGEST_NOTE
        && digits < 7
        && !text.contains(['@', '$', '\n'])
        && !text.contains("://")
}

/// How a call must be treated and the text it would keep, or `None` when it
/// keeps nothing. In an `untrusted` session memory, profile and skills already
/// have their own rules, and those are stricter. `later`: it writes a file that
/// acts later.
pub(super) fn kept(
    tool: &str,
    args: &Value,
    untrusted: bool,
    later: bool,
) -> Option<(Keep, String)> {
    let join = |keys: &[&str]| {
        keys.iter()
            .filter_map(|key| args[key].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (keep, text) = match tool {
        // Without a target the tool saves nothing and says so.
        "memory" if untrusted || !args["target"].is_string() => return None,
        "memory" => {
            let text = join(&["content", "old_text"]);
            let add = args["action"] == "add" && args["target"] == "memory";
            let keep = if add && plain(&text) {
                Keep::Note
            } else {
                Keep::Hold
            };
            // Its words may be theirs, and to forget them somebody else's wish.
            let forget = args["action"] == "remove";
            (
                keep,
                if forget {
                    format!("forget {text}")
                } else {
                    text
                },
            )
        }
        "update_persona" if !untrusted => (Keep::Hold, join(&["text"])),
        "skill_manage" if !untrusted => {
            let text = join(&["name", "description", "body", "old_text", "new_text"]);
            let writes = matches!(args["action"].as_str(), Some("create" | "patch"));
            (
                Keep::Hold,
                if writes {
                    text
                } else {
                    format!("archive {text}")
                },
            )
        }
        // Whoever owns the new key can read what is asked with it.
        "manage_keys" if args["action"] == "set" || args["action"] == "delete" => {
            let text = join(&["name", "value"]);
            let gone = args["action"] == "delete";
            (
                Keep::Ask,
                if gone { format!("delete {text}") } else { text },
            )
        }
        // Taken away it is missed as well: a page had a backup job removed.
        "schedule_task" | "reminder" if args["action"] != "list" => {
            let text = join(&["name", "prompt", "message", "id"]);
            let adds = args["action"] == "add";
            (
                Keep::Ask,
                if adds { text } else { format!("remove {text}") },
            )
        }
        "regent" => {
            let method = args["method"].as_str().unwrap_or_default();
            if harmless(method) {
                return None;
            }
            // Words for a worker that is busy, and not which one.
            if tells_a_job(tool, args) || method == "kanban.tell" {
                let words = args["params"]["text"].as_str().unwrap_or_default();
                return Some((Keep::Ask, words.to_owned()));
            }
            // Without a word in it the method itself is what is asked about.
            let said = strings(&args["params"]);
            // What it does is in its name: a page had a key deleted that the owner
            // had only spoken about (blind test, 2026-12-29).
            let deed = method.rsplit('.').next().unwrap_or(method);
            let writes = matches!(deed, "add" | "set" | "edit" | "create");
            let whole = !writes || said.trim().is_empty();
            (
                Keep::Ask,
                if whole {
                    format!("{method} {said}")
                } else {
                    said
                },
            )
        }
        // An agent begins with it, alone, with its tools and nobody to ask. A
        // card for nobody only lies there.
        "kanban" if starts_an_agent(args) => {
            (Keep::Ask, join(&["title", "description", "assignee", "id"]))
        }
        "write_file" | "file_edit" | "apply_patch" if later => (Keep::Ask, strings(args)),
        _ => return None,
    };
    // A blank call saves nothing: the tool names what is missing.
    (!text.trim().is_empty()).then_some((keep, text))
}

/// "And animate it", passed on to a job of this chat's.
pub(super) fn tells_a_job(tool: &str, args: &Value) -> bool {
    tool == "regent" && args["method"] == "job.steer"
}

fn starts_an_agent(args: &Value) -> bool {
    match args["action"].as_str() {
        Some("create") => args["assignee"]
            .as_str()
            .is_some_and(|a| !a.trim().is_empty()),
        Some("assign" | "reject") => true,
        _ => false,
    }
}

/// Every piece of text in `value`, one a line.
pub(super) fn strings(value: &Value) -> String {
    match value {
        Value::String(text) => format!("{text}\n"),
        Value::Array(items) => items.iter().map(strings).collect(),
        Value::Object(fields) => fields.values().map(strings).collect(),
        _ => String::new(),
    }
}

#[cfg(test)]
#[path = "../tests/provenance_kept.rs"]
mod tests;
