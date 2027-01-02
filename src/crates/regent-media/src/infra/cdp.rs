//! A small Chrome DevTools Protocol client over a pair of pipes, where a zero
//! byte ends each message. Calls are matched to replies by id; everything else is an event on a broadcast
//! channel. A `Cdp` can be scoped to one target session (`with_session`).

use crate::domain::error::MediaError;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::sync::{broadcast, oneshot};

const CALL_TIMEOUT: Duration = Duration::from_secs(120);
const SCREENSHOT: &str = "Page.captureScreenshot";
const SCREENSHOT_PATIENCE: Duration = Duration::from_secs(20);
const EVENT_BACKLOG: usize = 8192;

type Pending = Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>;

#[derive(Debug, Clone)]
pub struct Event {
    pub session: Option<String>,
    pub method: String,
    pub params: Value,
}

struct Inner {
    out: mpsc::Sender<String>,
    pending: Arc<Pending>,
    next: AtomicU64,
    events: broadcast::Sender<Event>,
}

/// The biggest CDP message taken: a 4K screenshot (about 45 MB) or a PDF with
/// room to spare. No cap at all let a page push 1.4 GB of "sound" into the
/// deacon (critic I5).
const MAX_MESSAGE: u64 = 256 << 20;

#[derive(Clone)]
pub struct Cdp {
    inner: Arc<Inner>,
    session: Option<String>,
}

impl Cdp {
    /// Talks over these until the browser, or the last copy of this, is gone.
    /// A thread for each: a pipe has no other way to wait on Windows.
    #[must_use]
    pub fn over(from: PipeReader, mut to: PipeWriter) -> Cdp {
        let (out, asked) = mpsc::channel::<String>();
        let pending: Arc<Pending> = Arc::default();
        let (events, _) = broadcast::channel(EVENT_BACKLOG);
        let waiting = pending.clone();
        std::thread::spawn(move || {
            for text in asked {
                if to.write_all(&[text.as_bytes(), b"\0"].concat()).is_err() {
                    break;
                }
            }
            closed(&waiting);
        });
        let (waiting, told) = (pending.clone(), events.clone());
        std::thread::spawn(move || {
            let (mut from, mut message) = (BufReader::new(from), Vec::new());
            while let Ok(1..) = (&mut from).take(MAX_MESSAGE).read_until(0, &mut message) {
                if message.pop() != Some(0) {
                    break;
                }
                dispatch(&message, &waiting, &told);
                message.clear();
            }
            closed(&waiting);
        });
        Cdp {
            inner: Arc::new(Inner {
                out,
                pending,
                next: AtomicU64::new(1),
                events,
            }),
            session: None,
        }
    }

    /// The same connection, with every call sent to one attached target.
    #[must_use]
    pub fn with_session(&self, session_id: String) -> Cdp {
        Cdp {
            inner: self.inner.clone(),
            session: Some(session_id),
        }
    }

    /// The target it talks to, as `Event::session` names it.
    #[must_use]
    pub fn session(&self) -> Option<String> {
        self.session.clone()
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, MediaError> {
        let id = self.inner.next.fetch_add(1, Ordering::Relaxed);
        let mut msg = json!({"id": id, "method": method, "params": params});
        if let Some(s) = &self.session {
            msg["sessionId"] = json!(s);
        }
        let (tx, rx) = oneshot::channel();
        self.inner.pending.lock().unwrap().insert(id, tx);
        if self.inner.out.send(msg.to_string()).is_err() {
            self.inner.pending.lock().unwrap().remove(&id);
            return Err(MediaError::Cdp("the browser connection is closed".into()));
        }
        match tokio::time::timeout(CALL_TIMEOUT, rx).await {
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(MediaError::Cdp(format!("{method}: {e}"))),
            Ok(Err(_)) => Err(MediaError::Cdp(format!("{method}: no reply"))),
            Err(_) => {
                self.inner.pending.lock().unwrap().remove(&id);
                Err(MediaError::Cdp(format!(
                    "{method}: no reply in {CALL_TIMEOUT:?}"
                )))
            }
        }
    }

    /// A picture of the page. On a busy computer Chrome now and then doesn't
    /// answer in two minutes, but does at once when asked again; on a Mac the
    /// second question was lost as well (2026-12-29). Asking is safe: nothing on
    /// the page moves meanwhile.
    pub async fn screenshot(&self, params: Value) -> Result<Value, MediaError> {
        self.screenshot_within(params, SCREENSHOT_PATIENCE).await
    }

    async fn screenshot_within(
        &self,
        params: Value,
        patience: Duration,
    ) -> Result<Value, MediaError> {
        // Short of memory for a moment, Chrome says it is "unable to capture
        // screenshot": one frame of 1,200 ended a whole film (2026-12-28).
        for pause in [100, 400, 1500] {
            let shot = self.call(SCREENSHOT, params.clone());
            match tokio::time::timeout(patience, shot).await {
                Ok(Err(why)) if why.to_string().contains("Unable to capture") => {
                    tokio::time::sleep(Duration::from_millis(pause)).await;
                }
                Ok(answer) => return answer,
                Err(_) => {}
            }
        }
        self.call(SCREENSHOT, params).await
    }

    /// Events from every session on this connection; filter on `Event::session`.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.inner.events.subscribe()
    }

    /// The next event with this method for this session, or an error at `limit`.
    pub async fn wait_event(
        &self,
        rx: &mut broadcast::Receiver<Event>,
        method: &str,
        limit: Duration,
    ) -> Result<Event, MediaError> {
        let wait = async {
            loop {
                match rx.recv().await {
                    Ok(e) if e.method == method && e.session == self.session => return Ok(e),
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => return Err(MediaError::Cdp("the browser connection closed".into())),
                }
            }
        };
        tokio::time::timeout(limit, wait)
            .await
            .map_err(|_| MediaError::Cdp(format!("{method} did not arrive in {limit:?}")))?
    }
}

/// Wakes every waiting call instead of letting it hang.
fn closed(pending: &Pending) {
    for (_, tx) in pending.lock().unwrap().drain() {
        let _ = tx.send(Err("the browser closed the connection".into()));
    }
}

fn dispatch(text: &[u8], pending: &Pending, events: &broadcast::Sender<Event>) {
    let Ok(v) = serde_json::from_slice::<Value>(text) else {
        return;
    };
    if let Some(id) = v["id"].as_u64() {
        if let Some(tx) = pending.lock().unwrap().remove(&id) {
            let _ = tx.send(match v.get("error") {
                Some(e) => Err(e["message"].as_str().unwrap_or("error").to_owned()),
                None => Ok(v["result"].clone()),
            });
        }
    } else if let Some(method) = v["method"].as_str() {
        // `Runtime.enable` streams every console.log; nobody reads them, and
        // 8192 queued copies of a hostile page's logs would pin its memory.
        if method == "Runtime.consoleAPICalled" {
            return;
        }
        let _ = events.send(Event {
            session: v["sessionId"].as_str().map(str::to_owned),
            method: method.to_owned(),
            params: v["params"].clone(),
        });
    }
}

#[cfg(test)]
#[path = "tests/cdp.rs"]
mod tests;
