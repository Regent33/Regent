//! `library.*`: the owner's second brain (`regent library`).
//!
//! - `library.add {path, yes?}`: without `yes` it answers with the size and a
//!   rough cost, and does nothing. With it, the source and its pages are
//!   added. Detached: it waits for a model.
//! - `library.list {}` → `{folder, pages, sources}`.
//! - `library.show {page}` → `{text}`.
//! - `library.graph {}` → `{folder, sources, nodes, edges}`, for the App.
//! - `library.check {}` → `{findings: [{kind, pages, text}]}`, read off the
//!   pages. `{deep}` answers with what it costs to have the model look for lines
//!   that disagree, and `{deep, yes}` with those. It changes no file.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_graph::library::Claim;
use serde_json::{Value, json};
use std::sync::Arc;

/// Whether the request carries `flag: true`, and nothing that only looks it.
fn says(req: &RpcRequest, flag: &str) -> bool {
    req.params.get(flag) == Some(&Value::Bool(true))
}

impl Dispatcher {
    pub(super) fn library_add(&self, req: RpcRequest) {
        let Some(path) = req.params.get("path").and_then(Value::as_str) else {
            self.send(err_response(req.id, -32602, "missing path"));
            return;
        };
        let (path, yes) = (path.to_owned(), says(&req, "yes"));
        let sessions = Arc::clone(&self.sessions);
        self.library_reply(
            req.id,
            async move { sessions.library_add(&path, yes).await },
        );
    }

    pub(super) fn library_check(&self, req: RpcRequest) {
        let (deep, yes) = (says(&req, "deep"), says(&req, "yes"));
        let sessions = Arc::clone(&self.sessions);
        self.library_reply(
            req.id,
            async move { sessions.library_check(deep, yes).await },
        );
    }

    /// Answers when `work` is done, without holding up other requests: it may
    /// wait for a model, or for a whole folder of files.
    pub(super) fn library_reply(
        &self,
        id: Option<Value>,
        work: impl Future<Output = Result<Value, String>> + Send + 'static,
    ) {
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let reply = match work.await {
                Ok(done) => ok_response(id, done),
                Err(error) => err_response(id, -32000, error),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn library_list(&self, req: RpcRequest) {
        let library = self.sessions.library();
        let listed = library.titles().and_then(|pages| {
            let sources = library.sources()?;
            Ok(json!({"folder": library.root(), "pages": pages, "sources": sources}))
        });
        self.send(match listed {
            Ok(listed) => ok_response(req.id, listed),
            Err(e) => err_response(req.id, -32000, e.to_string()),
        });
    }

    pub(super) fn library_graph(&self, req: RpcRequest) {
        let library = self.sessions.library();
        let drawn = library.graph().and_then(|graph| {
            let node = |(title, said): &(String, Vec<Claim>)| {
                let claim = |c: &Claim| json!({"claim": c.claim, "source": c.source});
                let claims: Vec<_> = said.iter().map(claim).collect();
                json!({"id": title, "kind": "page", "name": title, "claims": claims})
            };
            let edge = |(src, dst): &(String, String)| {
                json!({"src": src, "dst": dst, "relation": "see_also", "weight": 1})
            };
            Ok(json!({
                "folder": library.root(),
                "sources": library.sources()?.len(),
                "nodes": graph.pages.iter().map(node).collect::<Vec<_>>(),
                "edges": graph.links.iter().map(edge).collect::<Vec<_>>(),
            }))
        });
        self.send(match drawn {
            Ok(drawn) => ok_response(req.id, drawn),
            Err(e) => err_response(req.id, -32000, e.to_string()),
        });
    }

    pub(super) fn library_show(&self, req: RpcRequest) {
        let Some(page) = req.params.get("page").and_then(Value::as_str) else {
            self.send(err_response(req.id, -32602, "missing page"));
            return;
        };
        self.send(match self.sessions.library().page(page) {
            Ok(Some(text)) => ok_response(req.id, json!({"text": text})),
            Ok(None) => err_response(req.id, -32000, format!("no page is called '{page}'")),
            Err(e) => err_response(req.id, -32000, e.to_string()),
        });
    }
}
