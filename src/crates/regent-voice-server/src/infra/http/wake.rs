//! What only the recognizer on this computer hears, whichever one calls use.
//!
//! `/call/wake`: did this piece of speech start with "Hey Regent"? The answer
//! says yes or no, and the words after the phrase; nothing is logged or kept,
//! and no agent is asked.

use super::call::valid_token;
use super::{AppState, err};
use crate::domain::wake::{Wake, wake};
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Deserialize)]
pub(super) struct Piece {
    /// `1`: the speaker has stopped.
    done: Option<String>,
    /// `1`: Ruth is who speaks, so "Hey Ruth" counts too.
    ruth: Option<String>,
}

fn yes(asked: &Option<String>) -> bool {
    asked.as_deref() == Some("1")
}

pub(super) async fn call_wake(
    State(state): State<Arc<AppState>>,
    Query(piece): Query<Piece>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let heard = match here(&state, &headers, body, Some("en"), true).await {
        // The phrase is English, so the English recognizer hears it.
        Ok(heard) => heard,
        Err(refused) => return refused,
    };
    let (woken, again, rest) = match wake(&heard, yes(&piece.done), yes(&piece.ruth)) {
        Wake::No => (false, false, String::new()),
        Wake::Maybe => (false, true, String::new()),
        Wake::Heard(rest) => (true, false, rest),
    };
    Json(json!({"wake": woken, "again": again, "rest": rest})).into_response()
}

/// `/call/words`: what somebody says while Regent talks, so far. The App
/// compares it with his own words, and he stops as soon as it is theirs.
pub(super) async fn call_words(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    match here(&state, &headers, body, None, false).await {
        Ok(heard) => Json(json!({"heard": heard.trim()})).into_response(),
        Err(refused) => refused,
    }
}

/// `body` as the recognizer on this computer hears it. `all_day`: asked at every
/// sound in the room.
async fn here(
    state: &AppState,
    headers: &HeaderMap,
    body: Bytes,
    language: Option<&'static str>,
    all_day: bool,
) -> Result<String, Response> {
    if !valid_token(state, headers) {
        let why = "missing or wrong call token";
        return Err(err(StatusCode::UNAUTHORIZED, why));
    }
    let asr = state.engines.read().await.asr.clone();
    let Some(ears) = asr.and_then(|asr| asr.on_this_computer()) else {
        let why = "no speech recognizer on this computer yet";
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, why));
    };
    let thrifty = all_day.then(|| ears.all_day()).flatten();
    if all_day && thrifty.is_none() {
        super::rest::came(state).await; // the one that hears has to stay
    }
    let hear = move || match thrifty {
        Some(ear) => ear.transcribe(&body, language),
        None => ears.glance(&body, language),
    };
    let heard = tokio::task::spawn_blocking(hear).await;
    let Ok(Ok(heard)) = heard else {
        let why = "that couldn't be heard";
        return Err(err(StatusCode::INTERNAL_SERVER_ERROR, why));
    };
    Ok(heard)
}

#[cfg(test)]
#[path = "wake_tests.rs"]
mod tests;
