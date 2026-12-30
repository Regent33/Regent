//! The agentic brain: a newline-delimited JSON-RPC 2.0 client over the
//! regent-deacon's stdio — the SAME transport the CLI uses. A reader task
//! demuxes responses (by id) from streamed notifications; `stream_turn` yields
//! the reply token-by-token and a new turn first interrupts any in-flight one
//! (latest-wins).

use crate::domain::rpc::{RpcEvent, classify};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{Mutex, mpsc, oneshot};

pub mod files;
mod jobs;
pub mod keep;
mod mailboxes;
mod sessions;
mod stream;

const VOICE_CONVERSATION_KEY: &str = "butler:voice";
/// Butler can draw a question card, so it says so. Without this the deacon
/// deliberately withholds `question.request` and flattens every structured
/// question to numbered text a caller would have to answer by reciting a
/// number — see ADR-046.
const QUESTION_CAPABILITY: [&str; 1] = ["questions"];

/// A request made ahead: its id, and who hears the answer.
type Ahead = (u64, mpsc::UnboundedSender<Option<String>>);

pub struct DeaconRpc {
    writer: Mutex<Box<dyn AsyncWrite + Send + Unpin>>,
    pending: Arc<StdMutex<HashMap<i64, oneshot::Sender<Value>>>>,
    events: Arc<mailboxes::Mailboxes>,
    next_id: AtomicI64,
    session: Mutex<Option<String>>,
    /// Every session this server started (see `sessions.rs`).
    own: Mutex<HashSet<String>>,
    /// What each call was handed and not asked about yet (see `files.rs`).
    files: files::Files,
    /// Last model confirmed on this child. Butler rereads main chat's persisted
    /// provider/model before every turn, but only sends `model.set` on change.
    model: Mutex<Option<String>>,
    /// Who waits for the words of the latest request made ahead.
    ahead: Arc<StdMutex<Option<Ahead>>>,
    /// Set when the deacon's stdout closes (process died) — the turn path
    /// checks this and respawns instead of echoing forever.
    dead: Arc<std::sync::atomic::AtomicBool>,
}

impl DeaconRpc {
    /// Client over arbitrary async pipes — the child's stdio in production,
    /// an in-memory duplex in tests.
    pub fn from_io(
        reader: impl AsyncRead + Send + Unpin + 'static,
        writer: impl AsyncWrite + Send + Unpin + 'static,
    ) -> Arc<Self> {
        let events = Arc::new(mailboxes::Mailboxes::default());
        let etx = events.clone();
        let pending: Arc<StdMutex<HashMap<i64, oneshot::Sender<Value>>>> =
            Arc::new(StdMutex::new(HashMap::new()));
        let pending_reader = Arc::clone(&pending);
        let dead = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dead_reader = Arc::clone(&dead);
        let ahead: Arc<StdMutex<Option<Ahead>>> = Arc::default();
        let ahead_reader = Arc::clone(&ahead);
        tokio::spawn(async move {
            let mut lines = BufReader::new(reader).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let Ok(msg) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                match classify(&msg) {
                    RpcEvent::Response(id) => {
                        if let Some(tx) = pending_reader.lock().unwrap().remove(&id) {
                            tx.send(msg).ok();
                        } else if msg.get("error").is_some() {
                            etx.failed(Some(id));
                        }
                    }
                    RpcEvent::Ignore => {}
                    RpcEvent::Words(id, words) => {
                        let waiting = ahead_reader.lock().unwrap();
                        if let Some((_, tx)) = waiting.as_ref().filter(|(n, _)| *n == id) {
                            tx.send(words).ok();
                        }
                    }
                    event => {
                        etx.route(event);
                    }
                }
            }
            dead_reader.store(true, Ordering::SeqCst);
            etx.failed(None);
            pending_reader.lock().unwrap().clear();
        });
        Arc::new(Self {
            writer: Mutex::new(Box::new(writer)),
            pending,
            events,
            next_id: AtomicI64::new(0),
            session: Mutex::new(None),
            own: Mutex::new(HashSet::new()),
            files: Default::default(),
            model: Mutex::new(None),
            ahead,
            dead,
        })
    }

    /// True once the deacon's pipe has closed (it exited or was killed).
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.dead.load(Ordering::SeqCst)
    }

    async fn write(&self, method: &str, params: &Value, id: Option<i64>) -> Result<(), ()> {
        let mut req = json!({"jsonrpc": "2.0", "method": method, "params": params});
        if let Some(id) = id {
            req["id"] = json!(id);
        }
        let line = format!("{req}\n");
        let mut w = self.writer.lock().await;
        w.write_all(line.as_bytes()).await.map_err(|_| ())?;
        w.flush().await.map_err(|_| ())
    }

    fn next_id(&self) -> i64 {
        self.next_id.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Send a request and await its response (`None` on timeout/write error).
    pub async fn call(&self, method: &str, params: Value, timeout: Duration) -> Option<Value> {
        let id = self.next_id();
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        if self.write(method, &params, Some(id)).await.is_err() {
            self.pending.lock().unwrap().remove(&id);
            return None;
        }
        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(v)) => Some(v),
            _ => {
                self.pending.lock().unwrap().remove(&id);
                None
            }
        }
    }

    /// Match this child deacon to the exact provider/model pair calls use. The
    /// first call probes its current model; later calls are no-ops until that
    /// choice changes. Never saved: it is the model of calls, not of chat.
    pub async fn sync_model(&self, desired: &str) -> Result<(), String> {
        let desired = desired.trim();
        if desired.is_empty() || desired.len() > 512 || desired.chars().any(char::is_control) {
            return Err("invalid Butler model selection".into());
        }
        let mut selected = self.model.lock().await;
        if selected.as_deref() == Some(desired) {
            return Ok(());
        }
        if selected.is_none() {
            let response = self
                .call("model.get", json!({}), Duration::from_secs(5))
                .await
                .ok_or_else(|| "the Butler agent did not report its model".to_owned())?;
            if let Some(error) = response.get("error") {
                return Err(format!("could not read the Butler model: {error}"));
            }
            let current = response
                .get("result")
                .and_then(|result| result.get("model"))
                .and_then(Value::as_str);
            if current == Some(desired) {
                *selected = Some(desired.to_owned());
                return Ok(());
            }
        }
        let response = self
            .call(
                "model.set",
                json!({"model": desired, "save": false}),
                Duration::from_secs(10),
            )
            .await
            .ok_or_else(|| "the Butler agent did not accept the selected model".to_owned())?;
        if let Some(error) = response.get("error") {
            return Err(format!("could not apply the chat model to Butler: {error}"));
        }
        let applied = response
            .get("result")
            .and_then(|result| result.get("model"))
            .and_then(Value::as_str);
        if applied != Some(desired) {
            return Err("the Butler agent acknowledged a different model".into());
        }
        *selected = Some(desired.to_owned());
        Ok(())
    }
}

#[cfg(test)]
#[path = "deacon_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "deacon/tests/fake.rs"]
pub(crate) mod fake;
