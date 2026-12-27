//! A pretend connector: an MCP server on this computer, speaking the real
//! protocol, with one tool.

use crate::server::Server;
use axum::Router;
use axum::body::Bytes;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// How it takes the next request.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Fine,
    WantsSignIn,
    /// Takes a tool call and never answers it.
    Silent,
}

pub struct Mcp {
    pub server: Server,
    mood: Arc<Mutex<Mood>>,
    /// What its tool was asked for.
    used: Arc<Mutex<Vec<Value>>>,
}

async fn answer(
    tool: Value,
    says: String,
    mood: Mood,
    used: Arc<Mutex<Vec<Value>>>,
    body: Bytes,
) -> Response {
    if mood == Mood::WantsSignIn {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let asked: Value = serde_json::from_slice(&body).unwrap_or_default();
    let result = match asked["method"].as_str() {
        Some("initialize") => {
            json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}})
        }
        Some("tools/list") => json!({"tools": [tool]}),
        Some("tools/call") => {
            used.lock()
                .unwrap()
                .push(asked["params"]["arguments"].clone());
            if mood == Mood::Silent {
                std::future::pending::<()>().await;
            }
            json!({"content": [{"type": "text", "text": says}]})
        }
        _ => return StatusCode::ACCEPTED.into_response(),
    };
    axum::Json(json!({"jsonrpc": "2.0", "id": asked["id"], "result": result})).into_response()
}

impl Mcp {
    /// One whose `tool` answers `says`. Only a tool that changes nothing runs
    /// without a question.
    pub fn open(tool: &str, changes_nothing: bool, says: &str) -> Self {
        let tool = json!({"name": tool, "description": "Made up.", "inputSchema": {"type": "object"},
            "annotations": {"readOnlyHint": changes_nothing}});
        let mood = Arc::new(Mutex::new(Mood::Fine));
        let used: Arc<Mutex<Vec<Value>>> = Arc::default();
        let (now, book, says) = (Arc::clone(&mood), Arc::clone(&used), says.to_owned());
        let routes = Router::new().fallback(move |body: Bytes| {
            let mood = *now.lock().unwrap();
            answer(tool.clone(), says.clone(), mood, Arc::clone(&book), body)
        });
        Self {
            server: Server::open(routes),
            mood,
            used,
        }
    }

    pub fn url(&self) -> String {
        format!("{}/mcp", self.server.url())
    }

    pub fn is(&self, mood: Mood) {
        *self.mood.lock().unwrap() = mood;
    }

    pub fn used(&self) -> Vec<Value> {
        self.used.lock().unwrap().clone()
    }
}
