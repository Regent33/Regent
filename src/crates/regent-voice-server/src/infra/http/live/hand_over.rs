//! The part of a live call that can act: Regent's own agent, in the call's own
//! session. It gets the caller's words as this computer heard them, never the
//! live model's version, so a model that was talked into something by a page it
//! heard of can't speak for the owner (ADR-052).
use super::super::{AppState, call::synced_agent};
use crate::application::turn::note::with_note;
use crate::domain::fence::FenceGate;
use crate::domain::speakable::{strip_markdown, strip_spoken};
use crate::infra::deacon::DeaconRpc;
use axum::body::Bytes;
use futures::future::{BoxFuture, FutureExt, Shared};
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{Sender, unbounded_channel};

/// Keeps the App's watchdog fed while the agent works.
const STILL_THERE: Duration = Duration::from_secs(4);
/// GPT-Live takes 500 tokens at a time, and nobody listens to more.
const MOST_SAID: usize = 1500;

pub(super) type Words = Shared<BoxFuture<'static, Option<String>>>;

/// What was said, heard with the listener calls use. Asked for at once: it is
/// the caption, what the agent gets, and what the conversation keeps.
pub(super) fn listen(state: &Arc<AppState>, wav: Bytes, language: Option<String>) -> Words {
    let state = Arc::clone(state);
    let heard = tokio::spawn(async move {
        let asr = state.speech().await.asr?;
        let heard = tokio::task::spawn_blocking(move || asr.transcribe(&wav, language.as_deref()));
        let heard = heard.await.ok()?.ok()?.trim().to_owned();
        (!heard.is_empty()).then_some(heard)
    });
    heard.map(|heard| heard.ok().flatten()).boxed().shared()
}

#[derive(Clone)]
pub(super) struct Caller {
    pub state: Arc<AppState>,
    pub session: String,
    pub words: Words,
    pub tx: Sender<String>,
    pub note: Option<String>,
    /// The agent's answer, kept in case the line to the live model breaks.
    pub answer: Arc<Mutex<Option<String>>>,
}

/// Cut off in the middle ("stop!"), the work stops too.
struct Running(Option<(Arc<DeaconRpc>, String)>);

impl Drop for Running {
    fn drop(&mut self) {
        if let Some((agent, session)) = self.0.take() {
            tokio::spawn(async move {
                let params = json!({"session_id": session});
                let wait = Duration::from_secs(5);
                agent.call("turn.interrupt", params, wait).await;
            });
        }
    }
}

impl Caller {
    /// Does what the caller asked for. Returns what the live model tells them.
    pub async fn ask(self) -> String {
        let Some(words) = self.words.clone().await else {
            return "Their words didn't come through. Ask them to say it once more.".into();
        };
        let Ok(Some(agent)) = synced_agent(&self.state).await else {
            return "Regent's engine isn't running, so this can't be done now. Tell them.".into();
        };
        let session = Some(self.session.as_str());
        let said = match agent.instant(session, &words).await {
            Some(done) => done,
            None => {
                let words = with_note(&words, self.note.as_deref());
                self.work(&agent, &words).await
            }
        };
        let said = cut(&strip_spoken(&strip_markdown(&said)));
        if said.is_empty() {
            return "Nothing came back. Say so, and offer to try again.".into();
        }
        *self.answer.lock().unwrap() = Some(said.clone());
        format!("Tell them this in a sentence or two, in their language: {said}")
    }

    async fn work(&self, agent: &Arc<DeaconRpc>, words: &str) -> String {
        let mut running = Running(Some((Arc::clone(agent), self.session.clone())));
        let (dtx, mut deltas) = unbounded_channel();
        let (ltx, mut lines) = unbounded_channel();
        let session = Some(self.session.as_str());
        let turn = agent.stream_turn_with_questions(session, words, dtx, Some(ltx));
        tokio::pin!(turn);
        let (mut full, mut said) = (String::new(), String::new());
        let (mut gate, mut drawn, mut over) = (FenceGate::new(), false, false);
        let mut tick = tokio::time::interval(STILL_THERE);
        loop {
            tokio::select! {
                () = &mut turn, if !over => over = true,
                Some(line) = lines.recv() => { self.tx.send(line.to_string()).await.ok(); }
                delta = deltas.recv() => {
                    let Some(delta) = delta else { break };
                    full.push_str(&delta);
                    said.push_str(&gate.push(&delta));
                    if gate.closed_fence() {
                        self.draw(&full).await;
                        drawn = true;
                    }
                }
                _ = tick.tick() => {
                    self.tx.send(json!({"keepalive": true}).to_string()).await.ok();
                }
            }
        }
        while let Ok(line) = lines.try_recv() {
            self.tx.send(line.to_string()).await.ok();
        }
        // The model forgot to close its block.
        if !drawn && full.contains("\"type\"") {
            self.draw(&full).await;
        }
        running.0 = None;
        said
    }

    async fn draw(&self, reply: &str) {
        self.tx.send(json!({"drawn": reply}).to_string()).await.ok();
    }
}

/// Whole sentences, as many as fit.
fn cut(text: &str) -> String {
    if text.len() <= MOST_SAID {
        return text.to_owned();
    }
    let mut end = MOST_SAID;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let part = &text[..end];
    let end = part.rfind(['.', '!', '?', '。']).map_or(end, |i| {
        i + part[i..].chars().next().map_or(0, char::len_utf8)
    });
    format!("{} (There is more: offer it.)", &part[..end])
}

#[cfg(test)]
#[path = "hand_over_tests.rs"]
mod tests;
