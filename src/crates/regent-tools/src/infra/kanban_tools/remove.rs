//! Taking cards off the board for good. The owner asked for it in the chat, so
//! Regent does it instead of handing them commands to type, but a deleted card
//! doesn't come back: they are shown which ones, and say yes.

use crate::domain::entities::ToolContext;
use regent_kernel::tool_error_json;
use regent_store::{KanbanTaskRow, Store};
use serde_json::{Value, json};

/// How many titles the question names.
const NAMED: usize = 5;

/// The cards a call means: `all`, or the ones in `id` / `ids`.
fn meant(store: &Store, board: &str, args: &Value) -> Result<Vec<KanbanTaskRow>, String> {
    let cards = store.list_tasks(board, None).map_err(|e| e.to_string())?;
    if args["all"] == true {
        return Ok(cards);
    }
    let one = args["id"].as_str().into_iter();
    let more = args["ids"].as_array().into_iter().flatten();
    let ids: Vec<&str> = one.chain(more.filter_map(Value::as_str)).collect();
    if ids.is_empty() {
        return Err("remove needs ids, or all: true".into());
    }
    if let Some(unknown) = ids.iter().find(|id| !cards.iter().any(|c| c.id == **id)) {
        return Err(format!(
            "no task {unknown} on this board; list shows the ids"
        ));
    }
    Ok(cards
        .into_iter()
        .filter(|card| ids.contains(&card.id.as_str()))
        .collect())
}

/// "delete 8 tasks: Order flour, Call the electrician and 6 more".
fn question(cards: &[KanbanTaskRow]) -> String {
    let names: Vec<&str> = cards.iter().take(NAMED).map(|c| c.title.as_str()).collect();
    let more = cards.len().saturating_sub(NAMED);
    let rest = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    let tasks = if cards.len() == 1 { "task" } else { "tasks" };
    format!("delete {} {tasks}: {}{rest}", cards.len(), names.join(", "))
}

pub(super) async fn remove(store: &Store, board: &str, args: &Value, ctx: &ToolContext) -> String {
    let cards = match meant(store, board, args) {
        Ok(cards) => cards,
        Err(why) => return tool_error_json(why),
    };
    // An agent is at work on it: stopping that is another wish.
    let (busy, cards): (Vec<_>, Vec<_>) = cards.into_iter().partition(|card| card.running);
    if !cards.is_empty() {
        let ask = question(&cards);
        let answer = ctx.ask_final("kanban", &ask, "deleted tasks don't come back");
        let answer = answer.await;
        if answer.denied() {
            let why = answer.feedback().unwrap_or("the owner said no");
            return tool_error_json(format!("nothing was deleted: {why}"));
        }
    }
    let mut removed = 0;
    for card in &cards {
        match store.drop_card(&card.id) {
            Ok(gone) => removed += usize::from(gone),
            Err(error) => return tool_error_json(format!("{removed} deleted, then: {error}")),
        }
    }
    let busy: Vec<&str> = busy.iter().map(|card| card.id.as_str()).collect();
    json!({"success": true, "removed": removed, "still_running": busy}).to_string()
}

#[cfg(test)]
#[path = "../tests/kanban_remove.rs"]
mod tests;
