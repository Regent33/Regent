//! A pretend model host, in the OpenAI format nearly every provider speaks.

use super::Server;
use axum::Router;
use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

pub enum Reply {
    Say(String),
    Use(&'static str, Value),
    Fail(u16),
}

/// One request the model host got.
#[derive(Clone, Debug)]
pub struct Asked {
    pub key: String,
    pub body: Value,
}

impl Asked {
    /// The last thing a person said in it.
    pub fn words(&self) -> String {
        let all = self.body["messages"].as_array().unwrap();
        let last = all.iter().rev().find(|m| m["role"] == "user");
        last.map(|m| {
            m["content"]
                .as_str()
                .map_or(m["content"].to_string(), str::to_owned)
        })
        .unwrap_or_default()
    }

    pub fn tools(&self) -> Vec<String> {
        let tools = self.body["tools"].as_array().cloned().unwrap_or_default();
        tools
            .iter()
            .map(|t| t["function"]["name"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Whether a tool has answered since the person last spoke.
    pub fn after_a_tool(&self) -> bool {
        self.body["messages"]
            .as_array()
            .unwrap()
            .last()
            .is_some_and(|m| m["role"] == "tool")
    }
}

pub struct Model {
    pub server: Server,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Model {
    /// A host that answers the way `brain` says.
    pub fn open(brain: impl Fn(&Asked) -> Reply + Send + Sync + 'static) -> Self {
        let asked: Arc<Mutex<Vec<Asked>>> = Arc::default();
        let (seen, brain) = (Arc::clone(&asked), Arc::new(brain));
        let routes = Router::new().fallback(move |headers: HeaderMap, body: Bytes| {
            let (seen, brain) = (Arc::clone(&seen), Arc::clone(&brain));
            async move {
                let key = headers
                    .get("authorization")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                let request = Asked {
                    key: key.trim_start_matches("Bearer ").to_owned(),
                    body: serde_json::from_slice(&body).unwrap_or_default(),
                };
                if !request.body["messages"].is_array() {
                    return StatusCode::NOT_FOUND.into_response();
                }
                seen.lock().unwrap().push(request.clone());
                spoken(&brain(&request), request.body["stream"] == true)
            }
        });
        Self {
            server: Server::open(routes),
            asked,
        }
    }

    /// One that says `words`, whatever it is asked.
    pub fn saying(words: &'static str) -> Self {
        Self::open(move |_| Reply::Say(words.to_owned()))
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

fn spoken(reply: &Reply, stream: bool) -> Response {
    let (part, why) = match reply {
        Reply::Fail(status) => {
            let error = json!({"error": {"message": "made-up failure"}});
            return (StatusCode::from_u16(*status).unwrap(), axum::Json(error)).into_response();
        }
        Reply::Say(words) => (json!({"role": "assistant", "content": words}), "stop"),
        Reply::Use(tool, args) => {
            let call = json!({"index": 0, "id": "c1", "type": "function",
                "function": {"name": tool, "arguments": args.to_string()}});
            (
                json!({"role": "assistant", "content": null, "tool_calls": [call]}),
                "tool_calls",
            )
        }
    };
    let field = if stream { "delta" } else { "message" };
    let body = json!({"choices": [{"index": 0, field: part, "finish_reason": why}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 2, "total_tokens": 12}});
    if stream {
        let events = format!("data: {body}\n\ndata: [DONE]\n\n");
        return ([("content-type", "text/event-stream")], events).into_response();
    }
    axum::Json(body).into_response()
}
