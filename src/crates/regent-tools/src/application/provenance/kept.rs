//! The calls whose effect stays after the chat ends, and how each one reads
//! to the owner. Split from `provenance.rs` (file-size rule).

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

/// `regent` tool methods that write something later chats read or run.
const LASTING: &[&str] = &[
    "persona.set",
    "skills.create",
    "agents.set",
    "cron.add",
    "cron.edit",
    "config.set",
    "kanban.create",
    "profile.create",
];

/// Files that something runs or obeys later without being asked: git's hooks,
/// a shell's start file, the list of who may sign in, an agent's own rules.
/// A folder ends in `/`; the rest are file names.
const ACTS_LATER: &[&str] = &[
    "/.git/",
    "/git~1/",
    "/.husky/",
    "/.githooks/",
    "/.ssh/",
    "/programs/startup/",
    "/.config/autostart/",
    "/launchagents/",
    "/.bashrc",
    "/.bash_profile",
    "/.zshrc",
    "/.zshenv",
    "/.profile",
    "profile.ps1",
    "/.vscode/tasks.json",
    "/.claude/",
    "/.mcp.json",
    "/agents.md",
    "/claude.md",
];

/// Whether a file tool's call writes one of [`ACTS_LATER`].
fn acts_later(args: &Value) -> bool {
    let named = args["path"].as_str().into_iter();
    let patched = args["patch"].as_str().unwrap_or_default().lines();
    named
        .chain(patched.filter(|line| line.starts_with("*** ")))
        .any(|path| {
            let name = path.rsplit(": ").next().unwrap_or(path);
            let path = format!("/{}", name.replace('\\', "/").to_lowercase());
            // Windows opens `x.md.`, `x.md ` and `x.md::$DATA` as `x.md`.
            let path = path
                .trim_end_matches("::$data")
                .trim_end_matches(['.', ' ']);
            ACTS_LATER.iter().any(|part| match part.ends_with('/') {
                true => path.contains(part),
                false => path.ends_with(part),
            })
        })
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

/// How a call must be treated and the text it would keep, or `None` when it
/// keeps nothing. In an `untrusted` session memory, profile and skills already
/// have their own rules, and those are stricter.
pub(super) fn kept(tool: &str, args: &Value, untrusted: bool) -> Option<(Keep, String)> {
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
            (keep, text)
        }
        "update_persona" if !untrusted => (Keep::Hold, join(&["text"])),
        "skill_manage" if !untrusted => (
            Keep::Hold,
            join(&["name", "description", "body", "old_text", "new_text"]),
        ),
        // Whoever owns the new key can read what is asked with it.
        "manage_keys" if args["action"] == "set" || args["action"] == "delete" => {
            (Keep::Ask, join(&["name", "value"]))
        }
        "schedule_task" if args["action"] == "add" => (Keep::Ask, join(&["name", "prompt"])),
        "reminder" if args["action"] == "add" => (Keep::Ask, join(&["message"])),
        "regent" if LASTING.contains(&args["method"].as_str().unwrap_or_default()) => {
            (Keep::Ask, strings(&args["params"]))
        }
        "write_file" | "file_edit" | "apply_patch" if acts_later(args) => {
            (Keep::Ask, strings(args))
        }
        _ => return None,
    };
    // A blank call saves nothing: the tool names what is missing.
    (!text.trim().is_empty()).then_some((keep, text))
}

/// Every piece of text in `value`, one a line.
fn strings(value: &Value) -> String {
    match value {
        Value::String(text) => format!("{text}\n"),
        Value::Array(items) => items.iter().map(strings).collect(),
        Value::Object(fields) => fields.values().map(strings).collect(),
        _ => String::new(),
    }
}

/// The call in words the owner can judge: what exactly would be kept.
#[must_use]
pub fn describe(tool: &str, args: &Value) -> String {
    let text = |key: &str| args[key].as_str().unwrap_or_default();
    let action = text("action");
    match (tool, action) {
        ("memory", "add") => text("content").to_owned(),
        ("memory", "replace") => {
            format!("Change \"{}\" to \"{}\"", text("old_text"), text("content"))
        }
        ("memory", _) => format!("Forget \"{}{}\"", text("content"), text("old_text")),
        ("update_persona", _) => format!("{} ({action}): {}", text("target"), text("text")),
        ("skill_manage", "create") => format!(
            "New skill \"{}\": {}\n\n{}",
            text("name"),
            text("description"),
            text("body")
        ),
        ("skill_manage", "patch") => format!(
            "Change the skill \"{}\"\n\nfrom:\n{}\n\nto:\n{}",
            text("name"),
            text("old_text"),
            text("new_text")
        ),
        ("skill_manage", _) => format!("Archive the skill \"{}\"", text("name")),
        // Never the key itself.
        ("manage_keys", "set") => format!("Replace your key {}", text("name")),
        ("manage_keys", _) => format!("Delete your key {}", text("name")),
        ("schedule_task", _) => format!(
            "Run {} (\"{}\"): {}",
            text("schedule"),
            text("name"),
            text("prompt")
        ),
        ("reminder", _) => format!(
            "Remind you ({}{}): {}",
            text("at"),
            text("every"),
            text("message")
        ),
        ("regent", _) => format!("{} {}", text("method"), args["params"]),
        ("write_file", _) => format!("Write {}\n\n{}", text("path"), text("content")),
        ("file_edit", _) => format!(
            "Change {}\n\nfrom:\n{}\n\nto:\n{}",
            text("path"),
            text("old_string"),
            text("new_string")
        ),
        ("apply_patch", _) => text("patch").to_owned(),
        _ => args.to_string(),
    }
}
