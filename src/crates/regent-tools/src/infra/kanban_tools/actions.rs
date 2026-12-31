//! What each action of the `kanban` tool does to the board.

use regent_kernel::tool_error_json;
use regent_store::Store;
use serde_json::{Value, json};

pub(super) fn run_kanban_action(store: &Store, board: &str, worker: &str, args: &Value) -> String {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let result = match action {
        "create" => create(store, board, worker, args),
        "list" => list(store, board, args),
        "claim" => claim(store, worker, args),
        "assign" => assign(store, args),
        // Guarded review flow: each step only fires from the expected column.
        "submit" => transition(store, args, "in_progress", "in_review"),
        "approve" => transition(store, args, "in_review", "done"),
        "reject" => reject(store, args),
        "block" => block(store, args),
        "archive" => archive(store, args),
        other => return tool_error_json(format!("unknown kanban action '{other}'")),
    };
    match result {
        Ok(value) => value.to_string(),
        Err(message) => tool_error_json(message),
    }
}

fn create(store: &Store, board: &str, worker: &str, args: &Value) -> Result<Value, String> {
    let Some(title) = args.get("title").and_then(Value::as_str) else {
        return Err("create needs a title".into());
    };
    let description = args
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("");
    // Checked before the card exists: a refused name leaves no orphan card.
    let assignee = agent_named(store, args)?;
    let mine = args["now"] == true && assignee.is_none();
    if mine
        && let Some(id) = store
            .card_at_work(board, title)
            .map_err(|e| e.to_string())?
    {
        return Ok(
            json!({"success": true, "id": id, "assignee": null, "claimed": true,
            "note": "this card was there already"}),
        );
    }
    let id = format!("task_{}", uuid::Uuid::new_v4().simple());
    store
        .create_task(&id, board, title, description)
        .map_err(|e| e.to_string())?;
    if let Some(name) = &assignee {
        store.assign_task(&id, name).map_err(|e| e.to_string())?;
    }
    // Made and taken in one step: a card nobody took went stale on the board.
    let claimed = mine && store.claim_task(&id, worker).map_err(|e| e.to_string())?;
    Ok(json!({"success": true, "id": id, "assignee": assignee, "claimed": claimed}))
}

/// Hands a waiting (`todo`) task to a named agent; the board dispatcher then
/// claims and runs it as that agent.
fn assign(store: &Store, args: &Value) -> Result<Value, String> {
    let Some(id) = args.get("id").and_then(Value::as_str) else {
        return Err("assign needs a task id".into());
    };
    let Some(name) = agent_named(store, args)? else {
        return Err("assign needs an assignee: the name of an agent".into());
    };
    if !store.assign_task(id, &name).map_err(|e| e.to_string())? {
        return Err(format!(
            "task {id} isn't waiting in todo, so it can't be handed to {name}"
        ));
    }
    Ok(json!({"success": true, "assignee": name}))
}

/// The `assignee` a call names, checked against the named agents. A name that
/// isn't one is refused with the names that are, so the model can correct it.
fn agent_named(store: &Store, args: &Value) -> Result<Option<String>, String> {
    let Some(name) = args
        .get("assignee")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|n| !n.is_empty())
    else {
        return Ok(None);
    };
    if store.find_agent(name).map_err(|e| e.to_string())?.is_some() {
        return Ok(Some(name.to_owned()));
    }
    let known: Vec<String> = store
        .list_agents()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|a| a.name)
        .collect();
    Err(if known.is_empty() {
        format!("no agent named '{name}', and there are none yet: make one with agents.set first")
    } else {
        format!(
            "no agent named '{name}'; the agents are: {}",
            known.join(", ")
        )
    })
}

/// Off the board, and back whenever the owner likes: so nobody is asked.
fn archive(store: &Store, args: &Value) -> Result<Value, String> {
    let ids = ids_in(args);
    if ids.is_empty() {
        return Err("archive needs ids; list shows them".into());
    }
    let mut stayed = Vec::new();
    for id in &ids {
        if !store.archive_card(id, true).map_err(|e| e.to_string())? {
            stayed.push(*id);
        }
    }
    let done = ids.len() - stayed.len();
    Ok(json!({"success": done > 0, "archived": done, "not_there_or_running": stayed}))
}

/// The cards a call names, in `id` or `ids`.
pub(super) fn ids_in(args: &Value) -> Vec<&str> {
    let one = args["id"].as_str().into_iter();
    let more = args["ids"].as_array().into_iter().flatten();
    one.chain(more.filter_map(Value::as_str)).collect()
}

fn list(store: &Store, board: &str, args: &Value) -> Result<Value, String> {
    let status = args.get("status").and_then(Value::as_str);
    let tasks = store.list_tasks(board, status).map_err(|e| e.to_string())?;
    let items: Vec<Value> = tasks
        .iter()
        .map(|t| {
            let mut card =
                json!({"id": t.id, "title": t.title, "status": t.status, "assignee": t.assignee});
            if let Some(from) = &t.outside {
                card["from_outside"] = json!(from);
            }
            // What came of it, for a card an agent handed in or got stuck on.
            let came_of_it = match t.status.as_str() {
                "blocked" => t.error.as_deref().or(t.result.as_deref()),
                _ => t.result.as_deref().or(t.error.as_deref()),
            };
            if let Some(text) =
                came_of_it.filter(|_| matches!(t.status.as_str(), "in_review" | "blocked"))
            {
                card["result"] = json!(text.chars().take(RESULT_SHOWN).collect::<String>());
            }
            card
        })
        .collect();
    Ok(json!({"tasks": items, "count": items.len()}))
}

/// How much of a result the list shows.
const RESULT_SHOWN: usize = 1_000;

/// Back to the agent that did it, with what is wrong; a card Regent works on
/// himself just goes back to in_progress.
fn reject(store: &Store, args: &Value) -> Result<Value, String> {
    let words = (args["description"].as_str().map(str::trim)).filter(|words| !words.is_empty());
    let id = args["id"].as_str().unwrap_or_default();
    let card = store.find_task(id).map_err(|e| e.to_string())?;
    match (card.filter(|card| card.job_id.is_some()), words) {
        (Some(_), None) => Err("say in 'description' what is wrong, so its agent knows".into()),
        (Some(_), Some(words)) => {
            let sent = store.send_card_back(id, words, false);
            Ok(json!({"success": sent.map_err(|e| e.to_string())?, "status": "todo"}))
        }
        (None, _) => transition(store, args, "in_review", "in_progress"),
    }
}

fn claim(store: &Store, worker: &str, args: &Value) -> Result<Value, String> {
    let Some(id) = args.get("id").and_then(Value::as_str) else {
        return Err("claim needs a task id".into());
    };
    let has_it = store
        .find_task(id)
        .map_err(|e| e.to_string())?
        .is_some_and(|card| {
            card.status == "in_progress" && card.assignee.as_deref() == Some(worker)
        });
    let claimed = has_it || store.claim_task(id, worker).map_err(|e| e.to_string())?;
    Ok(json!({"success": claimed, "claimed": claimed, "id": id, "assignee": worker}))
}

/// Valid from any column. What stops it stands on the card.
fn block(store: &Store, args: &Value) -> Result<Value, String> {
    let Some(id) = args.get("id").and_then(Value::as_str) else {
        return Err("this action needs a task id".into());
    };
    let why = args["description"].as_str().map(str::trim);
    let moved = store.block_card(id, why.filter(|why| !why.is_empty()));
    Ok(json!({"success": moved.map_err(|e| e.to_string())?, "status": "blocked"}))
}

/// A guarded column transition. `success` is false when the task isn't in the
/// expected `from` column (e.g. approving something that was never submitted).
fn transition(store: &Store, args: &Value, from: &str, to: &str) -> Result<Value, String> {
    let Some(id) = args.get("id").and_then(Value::as_str) else {
        return Err("this action needs a task id".into());
    };
    let moved = store
        .transition_task(id, from, to)
        .map_err(|e| e.to_string())?;
    Ok(json!({"success": moved, "status": if moved { to } else { from }}))
}
