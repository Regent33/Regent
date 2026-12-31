//! `kanban.*` handlers — the shared task board.

use super::Dispatcher;
use crate::application::session_manager::SessionManager;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use crate::domain::errors::DeaconError;
use serde_json::json;

/// The columns a card can be in, in their order on the board.
const COLUMNS: &[&str] = &["todo", "in_progress", "in_review", "done", "blocked"];

impl Dispatcher {
    pub(super) fn kanban_create(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(|v| v.as_str()).unwrap_or("");
        let title = text("title").trim();
        if title.is_empty() {
            self.send(err_response(req.id, -32602, "missing title"));
            return;
        }
        let agent = Some(text("agent").trim()).filter(|name| !name.is_empty());
        if let Some(why) = agent.and_then(|name| self.not_an_agent(name)) {
            self.send(err_response(req.id, -32602, why));
            return;
        }
        let by_owner = !self.caller.is_agent();
        match self
            .sessions
            .kanban_create(title, text("body"), agent, by_owner)
        {
            Ok(id) => self.send(ok_response(req.id, json!({ "id": id }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn kanban_list(&self, req: RpcRequest) {
        let status = req.params.get("status").and_then(|v| v.as_str());
        let listed = match req.params["archived"] == true {
            true => self.sessions.kanban_archived(),
            false => self.sessions.kanban_list(status),
        };
        match listed {
            Ok(tasks) => {
                let items: Vec<_> = tasks.iter().map(task_json).collect();
                self.send(ok_response(req.id, json!(items)));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn kanban_show(&self, req: RpcRequest) {
        let Some(id) = req.params.get("id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing id"));
            return;
        };
        match self.sessions.kanban_show(id) {
            Ok(Some(task)) => self.send(ok_response(req.id, task_json(&task))),
            Ok(None) => self.send(err_response(req.id, -32004, format!("no task {id}"))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// A new title, new details, or both.
    pub(super) fn kanban_edit(&self, req: RpcRequest) {
        let text = |key: &str| req.params[key].as_str().map(|v| v.trim().to_owned());
        let (title, body) = (text("title"), text("body"));
        if title.as_deref() == Some("") || (title.is_none() && body.is_none()) {
            self.send(err_response(req.id, -32602, "missing title or body"));
            return;
        }
        let by_owner = !self.caller.is_agent();
        self.kanban_move(req, |sessions, id| {
            sessions.kanban_edit(id, (title.as_deref(), body.as_deref()), by_owner)
        });
    }

    pub(super) fn kanban_assign(&self, req: RpcRequest) {
        let (Some(id), Some(worker)) = (
            req.params.get("id").and_then(|v| v.as_str()),
            req.params.get("worker").and_then(|v| v.as_str()),
        ) else {
            self.send(err_response(req.id, -32602, "missing id or worker"));
            return;
        };
        match self.sessions.kanban_assign(id, worker) {
            Ok(claimed) => self.send(ok_response(req.id, json!({ "claimed": claimed }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn kanban_set_status(&self, req: RpcRequest) {
        let status = (req.params.get("status").and_then(|v| v.as_str())).map(str::to_owned);
        match status {
            Some(to) if COLUMNS.contains(&to.as_str()) => {
                self.kanban_move(req, |sessions, id| sessions.kanban_set_status(id, &to));
            }
            _ => {
                let why = format!("status must be one of: {}", COLUMNS.join(", "));
                self.send(err_response(req.id, -32602, why));
            }
        }
    }

    /// The operations that take a card and say whether it could be done.
    pub(super) fn kanban_move(
        &self,
        req: RpcRequest,
        act: impl FnOnce(&SessionManager, &str) -> Result<bool, DeaconError>,
    ) {
        let Some(id) = req.params.get("id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing id"));
            return;
        };
        match act(&self.sessions, id) {
            Ok(ok) => self.send(ok_response(req.id, json!({ "ok": ok }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// Tells the agent at work on a card something; it reads that before its
    /// next step. `ok: false`: nobody works on the card now.
    pub(super) fn kanban_tell(&self, mut req: RpcRequest) {
        let id = req.params["id"].as_str().unwrap_or_default();
        let card = match self.sessions.kanban_show(id) {
            Ok(card) => card.filter(|card| card.running),
            Err(e) => return self.send(err_response(req.id, -32000, e.to_string())),
        };
        let Some(job) = card.and_then(|card| card.job_id) else {
            return self.send(ok_response(req.id, json!({ "ok": false })));
        };
        req.params["id"] = json!(job);
        self.send(match self.ask_worker("job.steer", &req.params) {
            Ok((ok, note)) => ok_response(req.id, json!({ "ok": ok, "note": note })),
            Err(why) => err_response(req.id, -32602, why),
        });
    }

    pub(super) fn kanban_send_back(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(|v| v.as_str()).unwrap_or("");
        let (id, words) = (text("id"), text("words").trim());
        if id.is_empty() || words.is_empty() {
            self.send(err_response(req.id, -32602, "missing id or words"));
            return;
        }
        let by_owner = !self.caller.is_agent();
        match self.sessions.kanban_send_back(id, words, by_owner) {
            Ok(Some(mut done)) => {
                done["ok"] = json!(true);
                self.send(ok_response(req.id, done));
            }
            Ok(None) => self.send(ok_response(req.id, json!({ "ok": false }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// Why `name` can't be given a card, if it can't. Regent himself can.
    fn not_an_agent(&self, name: &str) -> Option<String> {
        if name == "regent" {
            return None;
        }
        match self.sessions.agents_show(name) {
            Ok(Some(_)) => None,
            Ok(None) => Some(format!("no agent '{name}'")),
            Err(error) => Some(error.to_string()),
        }
    }
}

/// A provider's refusal in the words the chat uses for it. A card showed the
/// provider's raw JSON.
fn why_it_failed(error: &str) -> String {
    if error.contains("provider failure") {
        return super::prompt_ops::humanize_turn_error(error);
    }
    error.to_owned()
}

/// JSON shape for one kanban task (the `kanban.*` surface).
fn task_json(t: &regent_store::KanbanTaskRow) -> serde_json::Value {
    json!({
        "id": t.id,
        "board": t.board,
        "title": t.title,
        "description": t.description,
        "status": t.status,
        "assignee": t.assignee,
        "created_at": t.created_at,
        "updated_at": t.updated_at,
        "started": t.wanted || t.running,
        "running": t.running,
        "activity": t.activity,
        "feedback": t.feedback,
        "result": t.result,
        "error": t.error.as_deref().map(why_it_failed),
        "job_id": t.job_id,
        "from_outside": t.outside,
    })
}

#[cfg(test)]
mod tests {
    use super::why_it_failed;

    #[test]
    fn a_card_says_why_it_failed_in_plain_words() {
        let raw = "core: provider failure: API error (HTTP 402): {\"error\":{\"message\":\"Insufficient credits\"}}";
        let said = why_it_failed(raw);
        assert!(said.contains("credit") && !said.contains('{'), "{said}");
        assert_eq!(why_it_failed("the agent gave up"), "the agent gave up");
    }
}
