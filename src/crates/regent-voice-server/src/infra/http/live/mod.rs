//! Live calls: one model hears and speaks, and passes on what needs doing. A
//! caller can select neither a URL nor a key: the owner's saved choice names
//! them, and its one address is on this computer.
mod abilities;
mod calls;
pub(super) mod control;
mod exchange;
mod hand_over;
mod output;
mod run;
mod socket;
#[cfg(test)]
mod tests;
mod wire;
use super::{AppState, call, err};
use axum::{
    body::{Body, Bytes},
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
pub use calls::Calls;
use calls::{TTL, With, dial};
use hand_over::Caller;
use output::Output;
use regent_speech::live::{self, Choice};
use run::{keep, run};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time::timeout};

/// A turn may wait for work: as long as any other call waits for the agent.
const MOST: Duration = Duration::from_secs(660);

fn read_env() -> String {
    std::fs::read_to_string(crate::infra::spawn::regent_home().join(".env")).unwrap_or_default()
}
fn value<'a>(env: &'a str, key: &str) -> Option<&'a str> {
    env.lines()
        .filter_map(|line| line.trim().split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, v)| v.trim().trim_matches('"'))
        .filter(|v| !v.is_empty())
}
/// The choice's key, unlocked. The one on this computer has none.
fn key_for(env: &str, choice: &Choice) -> Result<String, String> {
    if choice.model.is_local() {
        return Ok(String::new());
    }
    let name = choice.key_name();
    let saved = value(env, &name).ok_or("Live API key missing. Open Settings → API Keys.")?;
    Ok(regent_kernel::key_lock::open(&name, saved)?.into_owned())
}
pub(super) fn selected() -> Option<&'static str> {
    let env = read_env();
    Some(live::parse(value(&env, live::SETTING)?).ok()??.model.id)
}

#[derive(serde::Deserialize)]
pub(super) struct Request {
    model: String,
    language: Option<String>,
    /// Regent anywhere: where the caller is. For the agent, never the model.
    note: Option<String>,
}

/// Whose call this is, and the owner's choice with its key.
async fn chosen(
    state: &Arc<AppState>,
    model: &str,
    headers: &HeaderMap,
) -> Result<(String, Choice, String, With), Response> {
    if !call::valid_token(state, headers) {
        return Err(err(StatusCode::UNAUTHORIZED, "Invalid call token"));
    }
    let agent = state.deacon.read().await.clone();
    let Some(sid) = call::named_session(agent.as_ref(), headers).await? else {
        let why = "Live voice needs a named session.";
        return Err(err(StatusCode::BAD_REQUEST, why));
    };
    let file = crate::infra::spawn::regent_home().join(".env");
    let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
    let env = read_env();
    let saved = value(&env, live::SETTING).unwrap_or("off");
    let Ok(Some(choice)) = live::parse(saved) else {
        let why = "Live voice is off. Reopen the call.";
        return Err(err(StatusCode::CONFLICT, why));
    };
    if model != choice.model.id {
        let why = "Live model changed. Reopen the call.";
        return Err(err(StatusCode::CONFLICT, why));
    }
    let key = key_for(&env, &choice).map_err(|why| err(StatusCode::BAD_REQUEST, &why))?;
    Ok((sid, choice, key, (saved.to_owned(), modified)))
}

/// They started to speak: the line is opened now, so it is there when they are
/// done. Nothing of what they say goes out yet.
pub(super) async fn ready(
    State(state): State<Arc<AppState>>,
    Query(req): Query<Request>,
    headers: HeaderMap,
) -> Response {
    let (sid, choice, key, with) = match chosen(&state, &req.model, &headers).await {
        Ok(it) => it,
        Err(why) => return why,
    };
    let opened = state
        .live
        .open_early(&sid, with, |history| dial(choice, key, history));
    if let Some(when) = opened {
        let calls = Arc::clone(&state.live);
        tokio::spawn(async move {
            tokio::time::sleep(TTL).await;
            calls.hang_up(&sid, when);
        });
    }
    StatusCode::NO_CONTENT.into_response()
}

pub(super) async fn turn(
    State(state): State<Arc<AppState>>,
    Query(req): Query<Request>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let (sid, choice, key, with) = match chosen(&state, &req.model, &headers).await {
        Ok(it) => it,
        Err(why) => return why,
    };
    if body.len() > 60 * 32000 + 44 {
        return err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Limit a live voice turn to 60 seconds.",
        );
    }
    let Ok((16000, samples)) = crate::domain::wav::parse_pcm16_mono(&body) else {
        return err(StatusCode::BAD_REQUEST, "Expected 16 kHz mono WAV.");
    };
    if samples.len() < 1600 || !samples.iter().any(|v| v.abs() > 0.001) {
        return (
            [(header::CONTENT_TYPE, "application/x-ndjson")],
            "{\"noise\":true}\n",
        )
            .into_response();
    }
    let mut out = Output::default();
    let before = state.live.resume(&sid, &with, &out.said);
    let (tx, rx) = mpsc::channel::<String>(32);
    let pool = Arc::clone(&state.live);
    let caller = Caller {
        words: hand_over::listen(&state, body.clone(), req.language),
        state,
        session: sid.clone(),
        tx: tx.clone(),
        note: req.note,
        answer: Arc::default(),
    };
    tokio::spawn(async move {
        let result = tokio::select! {
            () = tx.closed() => Ok(None),
            r = timeout(MOST, run(&choice, &key, &samples, before, &caller, &mut out)) =>
                r.unwrap_or(Err("Live voice timed out.")),
        };
        keep(&caller, &out);
        drop(caller);
        let line = match result {
            Ok(line) => line,
            Err(message) => {
                let message = socket::said(choice.model, message);
                let _ = tx.send(json!({"error":message}).to_string()).await;
                return;
            }
        };
        // Cut off: the turn that did it opened a line of its own.
        let Some(line) = line else { return };
        let when = pool.park(&sid, with, line);
        drop(tx);
        tokio::time::sleep(TTL).await;
        pool.hang_up(&sid, when);
    });
    let stream = futures::stream::unfold(rx, |mut rx| async {
        rx.recv()
            .await
            .map(|s| (Ok::<_, std::convert::Infallible>(Bytes::from(s + "\n")), rx))
    });
    (
        [(header::CONTENT_TYPE, "application/x-ndjson")],
        Body::from_stream(stream),
    )
        .into_response()
}
