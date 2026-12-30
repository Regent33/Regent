//! `/call/ahead`: what someone has said so far, while they still hold the keys.
//! "Open Notepad and type hello" has Notepad open before they finish. Heard on
//! this computer only, never sent out to be written down twice, and it decides
//! nothing itself: the agent does (`turn.ahead`), under the same rules as a
//! finished request.

use super::call::{TurnQuery, named_session, valid_token};
use super::{AppState, err};
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// 16 s of 16 kHz speech: past that, the first request is long gone.
const MOST: usize = 16 * 32_000 + 44;
/// One at a time, so listening ahead never crowds out the turn itself.
static LISTENING: Semaphore = Semaphore::const_new(1);

pub(super) async fn call_ahead(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TurnQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let agent = state.deacon.read().await.clone();
    let session = match named_session(agent.as_ref(), &headers).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    let (Some(agent), Some(session)) = (agent, session) else {
        return err(StatusCode::BAD_REQUEST, "call session required");
    };
    let (done, again) = match hear(&state, q.language, body).await {
        Some(so_far) => agent.ahead(&session, &so_far).await,
        None => (false, false),
    };
    Json(json!({"done": done, "again": again})).into_response()
}

/// The words so far. `None`: this computer can't tell, so there is no use in
/// asking again.
async fn hear(state: &AppState, language: Option<String>, wav: Bytes) -> Option<String> {
    if wav.len() > MOST {
        return None;
    }
    let (listener, _) = state.engines.read().await.asr.clone()?.local_preview()?;
    let turn = LISTENING.try_acquire().ok()?;
    tokio::task::spawn_blocking(move || {
        let _turn = turn;
        listener.transcribe(&wav, language.as_deref()).ok()
    })
    .await
    .ok()?
}

#[cfg(test)]
#[path = "ahead_tests.rs"]
mod tests;
