//! A pretend Telegram: one bot, and whoever writes to it.

use super::{Server, until};
use axum::Router;
use axum::body::Bytes;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One thing the bot asked Telegram to do.
#[derive(Clone, Debug)]
pub struct Call {
    pub method: String,
    pub body: Value,
    /// The body as it came, for uploads.
    pub raw: String,
}

#[derive(Default)]
struct Town {
    updates: Vec<Value>,
    calls: Vec<Call>,
    files: HashMap<String, Vec<u8>>,
    /// What a method answers next instead of doing its work.
    instead: HashMap<String, VecDeque<(u16, Value)>>,
}

pub struct Telegram {
    pub server: Server,
    town: Arc<Mutex<Town>>,
}

pub const BOT: i64 = 700;
pub const BOT_NAME: &str = "Made_Up_bot";

async fn telegram(town: Arc<Mutex<Town>>, uri: Uri, body: Bytes) -> Response {
    let path = uri.path().trim_start_matches('/');
    if let Some(file) = path.strip_prefix("file/") {
        let name = file.split_once('/').map_or("", |(_, name)| name);
        let found = town.lock().unwrap().files.get(name).cloned();
        return match found {
            Some(bytes) => bytes.into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        };
    }
    let method = path
        .split_once('/')
        .map_or("", |(_, method)| method)
        .to_owned();
    let call = Call {
        method: method.clone(),
        body: serde_json::from_slice(&body).unwrap_or_default(),
        raw: String::from_utf8_lossy(&body).into_owned(),
    };
    let offset = call.body["offset"].as_i64().unwrap_or_default();
    let asked = call.body.clone();
    {
        let mut town = town.lock().unwrap();
        town.calls.push(call);
        let instead = town.instead.get_mut(&method).and_then(VecDeque::pop_front);
        if let Some((status, body)) = instead {
            return (StatusCode::from_u16(status).unwrap(), axum::Json(body)).into_response();
        }
    }
    let result = match method.as_str() {
        "getMe" => json!({"id": BOT, "is_bot": true, "username": BOT_NAME}),
        "getUpdates" => {
            let mut next = None;
            for _ in 0..20 {
                next = town
                    .lock()
                    .unwrap()
                    .updates
                    .iter()
                    .find(|u| u["update_id"].as_i64() >= Some(offset))
                    .cloned();
                if next.is_some() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            json!(next.into_iter().collect::<Vec<_>>())
        }
        "getFile" => {
            json!({"file_id": asked["file_id"], "file_path": format!("in/{}", asked["file_id"].as_str().unwrap())})
        }
        _ => json!({"message_id": 1}),
    };
    axum::Json(json!({"ok": true, "result": result})).into_response()
}

impl Telegram {
    pub fn open() -> Self {
        let town: Arc<Mutex<Town>> = Arc::default();
        let here = Arc::clone(&town);
        let routes = Router::new()
            .fallback(move |uri: Uri, body: Bytes| telegram(Arc::clone(&here), uri, body));
        Self {
            server: Server::open(routes),
            town,
        }
    }

    /// Something arrives for the bot: a `message`, a `callback_query`.
    pub fn arrives(&self, kind: &str, what: Value) {
        let mut town = self.town.lock().unwrap();
        let id = town.updates.len() as i64 + 1;
        town.updates.push(json!({"update_id": id, kind: what}));
    }

    /// A person writes to the bot in private.
    pub fn writes(&self, person: i64, text: &str) {
        self.arrives(
            "message",
            json!({"message_id": 5, "text": text,
            "chat": {"id": person, "type": "private"}, "from": {"id": person}}),
        );
    }

    pub fn has_file(&self, id: &str, bytes: &[u8]) {
        self.town
            .lock()
            .unwrap()
            .files
            .insert(format!("in/{id}"), bytes.to_vec());
    }

    pub fn answers_next(&self, method: &str, status: u16, body: Value) {
        let mut town = self.town.lock().unwrap();
        town.instead
            .entry(method.to_owned())
            .or_default()
            .push_back((status, body));
    }

    pub fn calls(&self, method: &str) -> Vec<Call> {
        let town = self.town.lock().unwrap();
        town.calls
            .iter()
            .filter(|c| c.method == method)
            .cloned()
            .collect()
    }

    /// Everything said so far.
    pub fn said(&self) -> Vec<String> {
        let calls = self.calls("sendMessage");
        calls
            .iter()
            .map(|c| c.body["text"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    /// Waits until the bot has said `n` messages.
    pub fn hears(&self, n: usize) -> Vec<String> {
        until("the bot to answer", || {
            Some(self.said()).filter(|said| said.len() >= n)
        })
    }
}
