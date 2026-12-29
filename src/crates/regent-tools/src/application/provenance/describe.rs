//! How a call that stays reads to the owner. Split from `kept.rs` (file-size
//! rule).

use serde_json::Value;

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
        ("schedule_task" | "reminder", "remove" | "cancel") => {
            format!("{action} {}{}", text("id"), text("name"))
        }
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
        ("kanban", "create") => format!(
            "Give {} a task: {}\n\n{}",
            text("assignee"),
            text("title"),
            text("description")
        ),
        ("kanban", "assign") => format!("Give the card {} to {}", text("id"), text("assignee")),
        ("kanban", _) => format!("Send the card {} back: {}", text("id"), text("description")),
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
