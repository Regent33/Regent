//! `/call/wake`: did this piece of speech start with "Hey Regent"? Only the
//! recognizer on this computer hears it, whichever one calls use. The answer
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
}

pub(super) async fn call_wake(
    State(state): State<Arc<AppState>>,
    Query(piece): Query<Piece>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let asr = state.engines.read().await.asr.clone();
    let Some(ears) = asr.and_then(|asr| asr.on_this_computer()) else {
        return err(
            StatusCode::SERVICE_UNAVAILABLE,
            "no speech recognizer on this computer yet",
        );
    };
    // The phrase is English, so the English recognizer hears it.
    let heard = tokio::task::spawn_blocking(move || ears.transcribe(&body, Some("en"))).await;
    let Ok(Ok(heard)) = heard else {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "that couldn't be heard");
    };
    let (woken, again, rest) = match wake(&heard, piece.done.as_deref() == Some("1")) {
        Wake::No => (false, false, String::new()),
        Wake::Maybe => (false, true, String::new()),
        Wake::Heard(rest) => (true, false, rest),
    };
    Json(json!({"wake": woken, "again": again, "rest": rest})).into_response()
}

#[cfg(test)]
#[path = "wake_tests.rs"]
mod tests;
