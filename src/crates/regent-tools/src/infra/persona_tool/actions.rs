//! What `update_persona` and `read_persona` do with their arguments. Split
//! from `persona_tool.rs` (file-size rule).
//!
//! A4 (2026-10-24): a quarter of live `append` calls carried no `text` and
//! returned success, and four `set` calls with no text wiped a section. Blank
//! text is now an error that names the field, and never reaches the store.

use super::*;
use std::collections::HashSet;

pub(crate) fn run_persona_action(store: &Store, args: &Value) -> String {
    let (action, text) = match (text_arg(args, "action"), text_arg(args, "text")) {
        (Ok(action), Ok(text)) => (action.unwrap_or_default(), text),
        (Err(error), _) | (_, Err(error)) => return tool_error_json(error),
    };
    if !matches!(action, "set" | "append" | "remove") {
        return tool_error_json(format!(
            "unknown action '{action}': use set, append or remove (to read a section, call \
             read_persona)"
        ));
    }
    // Both checked before either is reported: the most common recorded
    // failure lacked a section AND text, and one retry should fix both.
    let (key, text) = match (persona_key(args), text) {
        (Ok(key), Some(text)) => (key, text),
        (Ok(_), None) => return tool_error_json(missing_text(action)),
        (Err(error), Some(_)) => return tool_error_json(error),
        (Err(error), None) => {
            return tool_error_json(format!("{error}; and {}", missing_text(action)));
        }
    };
    // The persona rides every system prompt, so it gets memory's write screen.
    if action != "remove"
        && let Some(marker) = regent_kernel::first_injection_marker(text)
    {
        return tool_error_json(format!(
            "`text` matches injection pattern '{marker}', so nothing was saved: state the fact \
             plainly and call again"
        ));
    }
    let result = match action {
        "set" => store
            .set_persona(&key, text)
            .map(|()| json!({ "success": true }))
            .map_err(|e| e.to_string()),
        "append" => append(store, &key, text),
        _ => remove(store, &key, text),
    };
    match result {
        Ok(v) => v.to_string(),
        Err(m) => tool_error_json(m),
    }
}

pub(super) fn read_persona_action(store: &Store, args: &Value) -> String {
    match persona_key(args).and_then(|key| store.get_persona(&key).map_err(|e| e.to_string())) {
        Ok(content) => json!({ "content": content }).to_string(),
        Err(m) => tool_error_json(m),
    }
}

/// `self` → `soul`; `user.<facet>`, or the older `user` + `section`, →
/// `about.<facet>`. A user write must name its facet: the old fallback to bare
/// `about` made reviewers write the wrong row while claiming the structured
/// profile had been updated.
fn persona_key(args: &Value) -> Result<String, String> {
    let facet = match text_arg(args, "target")?.unwrap_or_default() {
        "self" => return Ok("soul".into()),
        "user" => text_arg(args, "section")?.ok_or_else(|| {
            format!(
                "target 'user' needs a section: use target {}",
                USER_TARGETS.join(", ")
            )
        })?,
        other => other.strip_prefix("user.").ok_or_else(|| {
            format!(
                "unknown target '{other}': use self, {}",
                USER_TARGETS.join(", ")
            )
        })?,
    };
    let key = format!("about.{facet}");
    if regent_store::is_valid_persona_key(&key) {
        Ok(key)
    } else {
        Err(format!(
            "unknown profile section '{facet}': use target {}",
            USER_TARGETS.join(", ")
        ))
    }
}

fn missing_text(action: &str) -> String {
    let what = match action {
        "set" => "the section's full new text (set never clears a section)",
        "append" => "the line to add",
        _ => "the unique part of the line to drop",
    };
    format!("this {action} call had no `text`: put {what} in `text` and call again")
}

fn append(store: &Store, key: &str, text: &str) -> Result<Value, String> {
    let cur = store.get_persona(key).map_err(|e| e.to_string())?;
    let mut seen: HashSet<String> = cur.lines().map(normalize_line).collect();
    let additions: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| seen.insert(normalize_line(line)))
        .collect();
    if additions.is_empty() {
        return Ok(json!({ "success": true, "changed": false }));
    }
    let separator = if cur.trim().is_empty() { "" } else { "\n" };
    let next = format!("{}{separator}{}", cur.trim_end(), additions.join("\n"));
    store
        .set_persona(key, &next)
        .map(|()| json!({ "success": true, "changed": true }))
        .map_err(|e| e.to_string())
}

/// Drops the one line containing `text` (case and spacing ignored). None or
/// several matching is an error and nothing changes.
fn remove(store: &Store, key: &str, text: &str) -> Result<Value, String> {
    let cur = store.get_persona(key).map_err(|e| e.to_string())?;
    let needle = normalize_line(text);
    let lines: Vec<&str> = cur.lines().collect();
    let hits: Vec<usize> = (0..lines.len())
        .filter(|&i| normalize_line(lines[i]).contains(&needle))
        .collect();
    match hits[..] {
        [hit] => {
            let rest: Vec<&str> = lines
                .iter()
                .enumerate()
                .filter_map(|(i, line)| (i != hit).then_some(*line))
                .collect();
            store
                .set_persona(key, &rest.join("\n"))
                .map(|()| json!({ "success": true, "removed": lines[hit].trim() }))
                .map_err(|e| e.to_string())
        }
        [] => Err(format!(
            "no line contains '{text}'; call read_persona to see the section"
        )),
        _ => Err(format!(
            "'{text}' is in {} lines, so nothing was removed: {}. Use text only one line has",
            hits.len(),
            hits.iter()
                .map(|&i| format!("'{}'", lines[i].trim()))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn normalize_line(line: &str) -> String {
    line.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
