//! What the assistant did, in short: one line for a step, never its output.

use super::clean::{clean, one_line};
use serde_json::Value;

/// The part of a tool's input that says what it was about, best first.
const TELLING: &[&str] = &[
    "command",
    "cmd",
    "file_path",
    "path",
    "notebook_path",
    "pattern",
    "query",
    "url",
    "description",
    "prompt",
];
/// Steps written out in one go; the rest are counted.
const SHOWN: usize = 6;
const DETAIL: usize = 120;

/// `Used Bash: npm test`.
pub fn step(name: &str, input: &Value) -> String {
    let name = match one_line(name, 60) {
        none if none.is_empty() => "a tool".to_owned(),
        name => name,
    };
    let detail = match input {
        Value::String(text) => text.clone(),
        _ => TELLING
            .iter()
            .find_map(|key| said(&input[*key]))
            .unwrap_or_default(),
    };
    // Masked before it is cut: half a key is still a key.
    match one_line(&clean(&detail), DETAIL) {
        none if none.is_empty() => format!("Used {name}"),
        detail => format!("Used {name}: {detail}"),
    }
}

fn said(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        // `["bash", "-lc", "npm test"]`: the last one is the command.
        Value::Array(parts) => parts.last()?.as_str().map(str::to_owned),
        _ => None,
    }
}

/// Steps taken one after the other, as one paragraph.
pub fn paragraph(steps: &[String]) -> String {
    let shown = steps.iter().take(SHOWN);
    let mut lines: Vec<String> = shown.map(|s| format!("[{s}]")).collect();
    match steps.len().saturating_sub(SHOWN) {
        0 => {}
        1 => lines.push("[and 1 more step]".to_owned()),
        more => lines.push(format!("[and {more} more steps]")),
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{paragraph, step};
    use serde_json::json;

    #[test]
    fn a_step_says_what_it_was_about_and_no_more() {
        let bash = json!({"command": "npm test\nls", "timeout": 5});
        assert_eq!(step("Bash", &bash), "Used Bash: npm test");
        let shell = json!({"command": ["bash", "-lc", "ls -la"]});
        assert_eq!(step("shell", &shell), "Used shell: ls -la");
        let edit = json!({"file_path": "a.ts", "new_string": "long"});
        assert_eq!(step("Edit", &edit), "Used Edit: a.ts");
        assert_eq!(step("Think", &json!({"n": 1})), "Used Think");
        let call = format!("curl -H 'x-api-key: {}'", "opaque-9911-value");
        assert!(!step("Bash", &json!({"command": call})).contains("9911"));
    }

    #[test]
    fn many_steps_become_a_number() {
        let steps: Vec<String> = (0..9).map(|n| format!("Used Read: {n}")).collect();
        let text = paragraph(&steps);
        assert_eq!(text.lines().count(), 7);
        assert!(text.ends_with("[and 3 more steps]"), "{text}");
    }
}
