//! What a named agent remembers, over RPC (ADR-054): the owner reads, writes,
//! allows and forgets its notes; Regent may only propose one.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_store::{AgentNote, NOTES_LIMIT, NewNote, NoteSource};
use serde_json::{Value, json};

impl Dispatcher {
    pub(super) fn agents_notes(&self, req: RpcRequest) {
        let Some(name) = text(&req, "name") else {
            self.send(err_response(req.id, -32602, "missing name"));
            return;
        };
        match self.sessions.agent_notes(&name) {
            Ok(notes) => {
                let kept = notes.iter().filter(|note| !note.asks);
                let used: usize = kept.map(|note| note.content.chars().count()).sum();
                let items: Vec<_> = notes.iter().map(note_json).collect();
                let all = json!({ "notes": items, "used": used, "limit": NOTES_LIMIT });
                self.send(ok_response(req.id, all));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn agents_remember(&self, req: RpcRequest) {
        let (Some(agent), Some(content)) = (text(&req, "name"), text(&req, "note")) else {
            self.send(err_response(req.id, -32602, "missing name or note"));
            return;
        };
        // Regent may have read a page: what he wants noted waits for the owner.
        let (source, outside) = match self.caller.is_agent() {
            true => (NoteSource::Task, Some("a message from Regent".to_owned())),
            false => (NoteSource::Owner, None),
        };
        let asks = outside.is_some();
        let note = NewNote {
            agent,
            content,
            source,
            about: None,
            outside,
        };
        match self.sessions.agent_remember(&note) {
            Ok(id) => self.send(ok_response(req.id, json!({ "id": id, "waits": asks }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn agents_keep_note(&self, req: RpcRequest) {
        self.one_note(req, |name, id| self.sessions.agent_keep_note(name, id));
    }

    pub(super) fn agents_forget_note(&self, req: RpcRequest) {
        if req.params.get("all").and_then(Value::as_bool) == Some(true) {
            let Some(name) = text(&req, "name") else {
                self.send(err_response(req.id, -32602, "missing name"));
                return;
            };
            match self.sessions.agent_forget_all(&name) {
                Ok(count) => self.send(ok_response(req.id, json!({ "ok": true, "count": count }))),
                Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
            }
            return;
        }
        self.one_note(req, |name, id| self.sessions.agent_forget_note(name, id));
    }

    fn one_note(
        &self,
        req: RpcRequest,
        act: impl FnOnce(&str, i64) -> Result<bool, crate::domain::errors::DeaconError>,
    ) {
        let id = req.params.get("id").and_then(Value::as_i64);
        let (Some(name), Some(id)) = (text(&req, "name"), id) else {
            self.send(err_response(req.id, -32602, "missing name or id"));
            return;
        };
        match act(&name, id) {
            Ok(ok) => self.send(ok_response(req.id, json!({ "ok": ok }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }
}

fn text(req: &RpcRequest, key: &str) -> Option<String> {
    let value = req.params.get(key)?.as_str()?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn note_json(note: &AgentNote) -> Value {
    json!({
        "id": note.id,
        "content": note.content,
        "source": note.source,
        "about": note.about,
        "outside": note.outside,
        "waits": note.asks,
        "created_at": note.created_at,
    })
}
