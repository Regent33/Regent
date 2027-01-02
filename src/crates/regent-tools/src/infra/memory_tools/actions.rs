//! The `memory` tool's action dispatch (remember/pending/approve/forget…).
//! Split from `memory_tools.rs` (file-size rule).

use super::*;

/// Seven days for an external write proposal to be approved before it expires.
const PENDING_WRITE_TTL_SECS: f64 = 7.0 * 86_400.0;

const ADD_NEEDS_CONTENT: &str =
    "this add call had no `content`: put the entry text in `content` and call again";

pub(crate) fn run_memory_action(graph: &GraphMemory, args: &Value, external: bool) -> String {
    let fields = ["action", "target", "content", "old_text"].map(|key| text_arg(args, key));
    if let Some(error) = fields.iter().find_map(|field| field.as_ref().err()) {
        return tool_error_json(error);
    }
    let [action, target, content, old_text] = fields.map(|field| field.ok().flatten());
    // Checked before the target: an invented action ("view", "get") would
    // otherwise get a target error, and the retry would only invent again.
    let action = action.unwrap_or_default();
    if !matches!(action, "add" | "replace" | "remove") {
        return tool_error_json(format!(
            "unknown action '{action}': use add, replace or remove (to read memory, call \
             memory_search)"
        ));
    }
    // A missing target and a missing payload are named together, so one
    // retry fixes both (`{"action":"add"}` used to name only the target).
    let payload = missing_payload(action, content, old_text);
    let target = match (target.map(|target| shelf_of(target, args)), payload) {
        (Some(Ok(target)), None) => target,
        (Some(Ok(_)), Some(payload)) => return tool_error_json(payload),
        (Some(Err(error)), _) => return tool_error_json(error.to_string()),
        (None, payload) => {
            let no_target =
                format!("this {action} call had no `target`: use 'memory', 'user' or 'project'");
            return tool_error_json(match payload {
                Some(payload) => format!("{no_target}; and {payload}"),
                None => format!("{no_target} and call again"),
            });
        }
    };

    if external {
        // External sessions may only PROPOSE additions (staged for the owner
        // to approve via `memory.pending`/`memory.approve`); edits to what is
        // already trusted memory are refused outright.
        let staged = target.kind();
        return match (action, content) {
            (_, _) if staged == regent_graph::PROJECT_KIND => {
                tool_error_json("the notes of a project are kept by its owner's own sessions")
            }
            ("add", Some(content)) => match graph.stage_write(
                regent_graph::ENTRY_KIND,
                staged,
                content,
                Provenance::AgentInferred,
                None,
                Some(PENDING_WRITE_TTL_SECS),
            ) {
                Ok(id) => json!({
                    "success": true,
                    "result": format!(
                        "queued for the owner's approval (id {id}); it is NOT saved yet"),
                })
                .to_string(),
                Err(error) => tool_error_json(error.to_string()),
            },
            _ => tool_error_json(
                "memory edits from an externally-triggered session require the owner: \
                 only 'add' is accepted here, and it is queued for approval",
            ),
        };
    }

    perform(graph, target, action, content, old_text)
}

/// Where the call wants its entry. Which project is never the model's to say:
/// the tool writes it into `folder` (`in_its_project`).
pub(crate) fn shelf_of<'a>(target: &str, args: &'a Value) -> Result<Shelf<'a>, GraphError> {
    match (target, args["folder"].as_str()) {
        (regent_graph::PROJECT_KIND, Some(folder)) => Ok(Shelf::of_project(folder)),
        _ => MemoryTarget::parse(target).map(Shelf::from),
    }
}

/// The write a complete local call asks for, as the tool's reply.
fn perform(
    graph: &GraphMemory,
    target: Shelf<'_>,
    action: &str,
    content: Option<&str>,
    old_text: Option<&str>,
) -> String {
    let outcome = match (action, content, old_text) {
        ("add", Some(content), _) => graph.add_entry(target, content).map(|added| match added {
            AddOutcome::Added => "saved".to_owned(),
            AddOutcome::Duplicate => "already stored — no duplicate added".to_owned(),
        }),
        ("replace", Some(content), Some(old_text)) => graph
            .replace_entry(target, old_text, content)
            .map(|()| "replaced".to_owned()),
        ("remove", content, old_text) => remove(graph, target, content, old_text),
        // `missing_payload` refuses every incomplete call first; should that
        // ever change, the caller still gets an error to act on, not a panic.
        _ => {
            return tool_error_json(format!(
                "this {action} call is incomplete: give `content` (and `old_text` for replace), \
                 then call again"
            ));
        }
    };

    match outcome {
        Ok(message) => {
            let (used, limit) = graph.usage(target).unwrap_or((0, 0));
            json!({"success": true, "result": message, "usage": format!("{used}/{limit}")})
                .to_string()
        }
        // The budget error carries current entries so the agent can
        // consolidate in the same turn (never auto-compacted).
        Err(GraphError::BudgetExceeded {
            used,
            limit,
            attempted,
            entries,
        }) => json!({
            "success": false,
            "error": format!(
                "Memory at {used}/{limit} bytes. This write ({attempted} bytes) would exceed \
                 the limit. Consolidate now: 'replace' overlapping entries with shorter ones or \
                 'remove' stale ones (see current_entries), then retry — all in this turn. Bytes, not \n                 characters: non-Latin text costs 2-4 bytes each, and if the store is already \n                 over its limit only 'remove' can bring it back under."),
            "current_entries": entries,
            "usage": format!("{used}/{limit}"),
        })
        .to_string(),
        Err(error) => tool_error_json(error.to_string()),
    }
}

/// What this call lacks for its action, as the error to return. Blank text
/// counts as missing and never reaches the graph: an empty needle is a
/// substring of every entry, so a blank `remove` deleted whichever entry was
/// stored alone.
fn missing_payload(action: &str, content: Option<&str>, old_text: Option<&str>) -> Option<String> {
    match (action, content, old_text) {
        ("add", None, _) => Some(ADD_NEEDS_CONTENT.to_owned()),
        ("replace", content, old_text) if content.is_none() || old_text.is_none() => {
            let missing: Vec<&str> = [("`old_text`", old_text), ("`content`", content)]
                .into_iter()
                .filter_map(|(field, value)| value.is_none().then_some(field))
                .collect();
            Some(format!(
                "this replace call had no {}: put a unique part of the entry to change in \
                 `old_text` and its new text in `content`, then call again",
                missing.join(" or ")
            ))
        }
        ("remove", None, None) => {
            Some("remove needs `content` (the unique text of the entry to drop)".to_owned())
        }
        _ => None,
    }
}

/// `content` names the entry; `old_text` is the shape remove used to take, so
/// a call carrying both tries `old_text` when `content` matches nothing.
fn remove(
    graph: &GraphMemory,
    target: Shelf<'_>,
    content: Option<&str>,
    old_text: Option<&str>,
) -> Result<String, GraphError> {
    let Some(needle) = content.or(old_text) else {
        return Err(GraphError::NoMatch(String::new()));
    };
    match (graph.remove_entry(target, needle), content.and(old_text)) {
        (Err(GraphError::NoMatch(missed)), Some(old_text)) => {
            match graph.remove_entry(target, old_text) {
                Err(GraphError::NoMatch(_)) => Err(GraphError::NoMatch(missed)),
                other => other,
            }
        }
        (first, _) => first,
    }
    .map(|()| "removed".to_owned())
}

#[cfg(test)]
#[path = "../tests/memory_perform.rs"]
mod tests;
