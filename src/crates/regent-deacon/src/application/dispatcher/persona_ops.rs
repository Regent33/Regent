//! `persona.*` handlers — the DB-backed soul / user profile — and `profile.*`,
//! which names the set of them in use (the Profiles page of the App).

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use crate::domain::errors::DeaconError;
use regent_store::StoreError;
use serde_json::json;

#[path = "picture_ops.rs"]
mod picture_ops;

/// A name that is wrong or taken is the caller's to put right, and is told in
/// the store's own words; anything else went wrong here.
fn refusal(error: &DeaconError) -> (i32, String) {
    match error {
        DeaconError::Store(StoreError::Profile(why)) => (-32602, why.clone()),
        other => (-32000, other.to_string()),
    }
}

impl Dispatcher {
    pub(super) fn persona_get(&self, req: RpcRequest) {
        let key = req
            .params
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("soul");
        match self.sessions.persona_get(key) {
            Ok(content) => self.send(ok_response(
                req.id,
                json!({ "key": key, "content": content }),
            )),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// `profile.list` → `{profiles: [..], active: name}`.
    pub(super) fn profile_list(&self, req: RpcRequest) {
        match self.sessions.profile_list() {
            Ok((profiles, active)) => self.send(ok_response(
                req.id,
                json!({ "profiles": profiles, "active": active }),
            )),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// `profile.create {name}` — new empty profile; does not switch to it.
    pub(super) fn profile_create(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "profile.create needs 'name'"));
            return;
        };
        match self.sessions.profile_create(name) {
            Ok(()) => self.send(ok_response(req.id, json!({ "ok": true, "name": name }))),
            Err(e) => self.refuse(req, &e),
        }
    }

    /// `profile.rename {name, to}` — its character, notes and picture move with it.
    pub(super) fn profile_rename(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(|v| v.as_str());
        let (Some(name), Some(to)) = (text("name"), text("to")) else {
            let why = "profile.rename needs 'name' and 'to'";
            self.send(err_response(req.id, -32602, why));
            return;
        };
        match self.sessions.profile_rename(name, to) {
            Ok(()) => self.send(ok_response(req.id, json!({ "ok": true, "name": to }))),
            Err(e) => self.refuse(req, &e),
        }
    }

    /// `profile.delete {name}` → `{ok, active}` — the active one hands over to
    /// `default` first. Memories and chats belong to no profile, so they stay.
    pub(super) fn profile_delete(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "profile.delete needs 'name'"));
            return;
        };
        let active = |()| self.sessions.profile_list().map(|(_, active)| active);
        match self.sessions.profile_delete(name).and_then(active) {
            Ok(active) => self.send(ok_response(req.id, json!({ "ok": true, "active": active }))),
            Err(e) => self.refuse(req, &e),
        }
    }

    fn refuse(&self, req: RpcRequest, error: &DeaconError) {
        let (code, why) = refusal(error);
        self.send(err_response(req.id, code, why));
    }

    /// `profile.switch {name}` — takes effect for sessions built afterwards.
    pub(super) fn profile_switch(&self, req: RpcRequest) {
        let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "profile.switch needs 'name'"));
            return;
        };
        match self.sessions.profile_switch(name) {
            Ok(()) => self.send(ok_response(req.id, json!({ "ok": true, "active": name }))),
            Err(e) => self.refuse(req, &e),
        }
    }

    pub(super) fn persona_set(&self, req: RpcRequest) {
        let key = req.params.get("key").and_then(|v| v.as_str()).unwrap_or("");
        let content = req
            .params
            .get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if key == "constitution" {
            self.send(err_response(
                req.id,
                -32602,
                "the constitution can't be edited: put your own wishes in 'soul' or 'about'",
            ));
            return;
        }
        if !regent_store::is_valid_persona_key(key) {
            self.send(err_response(
                req.id,
                -32602,
                "key must be 'soul', 'about', or 'about.<identity|preferences|habits|constraints|goals>'",
            ));
            return;
        }
        match self.sessions.persona_set(key, content) {
            Ok(()) => self.send(ok_response(req.id, json!({ "ok": true }))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }
}
