//! What the tools put into a person's message by themselves: reminders,
//! editor notes, command output. Only the person's own words are kept.

/// Blocks that are never typed by a person, in either tool.
const BLOCKS: &[&str] = &[
    "system-reminder",
    "system-instruction",
    "command-message",
    "command-contents",
    "local-command-stdout",
    "local-command-stderr",
    "local-command-caveat",
    "bash-input",
    "bash-stdout",
    "bash-stderr",
    "task-notification",
    "teammate-message",
    "user-prompt-submit-hook",
    "session-start-hook",
    "ide_opened_file",
    "ide_selection",
    "ide_diagnostics",
    "new-diagnostics",
    "user_instructions",
    "user-instructions",
    "INSTRUCTIONS",
    "environment_context",
    "recommended_plugins",
    "skills_instructions",
    "permissions_instructions",
    "permissions-instructions",
    "permissions instructions",
    "collaboration_mode",
    "turn_context",
    "turn_aborted",
    "subagent_notification",
    "user_shell_command",
    "skill",
];

/// How a message starts that is a tool's own from beginning to end.
const WHOLE: &[&str] = &[
    "Caveat: The messages below were generated",
    "[Request interrupted by user",
    "This session is being continued from a previous conversation",
    "# AGENTS.md instructions",
    "Stop hook feedback:",
];

/// Codex' editor add-on writes this between its notes and the question.
const REQUEST: &str = "## My request for Codex:";

/// The person's own words in `text`; empty when there are none.
pub fn own_words(text: &str) -> String {
    let trimmed = text.trim_start();
    if WHOLE.iter().any(|w| trimmed.starts_with(w)) {
        return String::new();
    }
    let text = match text.split_once(REQUEST) {
        Some((notes, asked)) if notes.trim_start().starts_with('#') => asked,
        _ => text,
    };
    if !text.contains('<') {
        return text.trim().to_owned();
    }
    let mut text = typed_command(text).unwrap_or_else(|| text.to_owned());
    for tag in BLOCKS {
        cut_blocks(&mut text, tag);
    }
    text.trim().to_owned()
}

/// `/review the login page`, which Claude Code stores as three blocks. A
/// command without words of its own (`/clear`) says nothing.
fn typed_command(text: &str) -> Option<String> {
    let name = inside(text, "command-name")?;
    let words = inside(text, "command-args").unwrap_or_default().trim();
    Some(if words.is_empty() {
        String::new()
    } else {
        format!("{} {words}", name.trim())
    })
}

fn inside<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let (_, after) = text.split_once(&format!("<{tag}>"))?;
    Some(after.split_once(&format!("</{tag}>"))?.0)
}

/// Takes every `<tag …>…</tag>` out. One that never ends goes on to the last
/// letter: half a reminder is still a reminder.
fn cut_blocks(text: &mut String, tag: &str) {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut from = 0;
    while let Some(at) = text[from..].find(&open).map(|i| from + i) {
        let after = at + open.len();
        if !text[after..].starts_with(|c: char| c == '>' || c.is_whitespace()) {
            from = after;
            continue;
        }
        let end = text[after..].find(&close);
        let end = end.map_or(text.len(), |i| after + i + close.len());
        text.replace_range(at..end, "");
        from = at;
    }
}

#[cfg(test)]
#[path = "tests/injected.rs"]
mod tests;
