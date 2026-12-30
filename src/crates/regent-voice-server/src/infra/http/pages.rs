//! `/health` and `/prove`, open to anybody on this computer. The pages that
//! were here, a call in the browser, were retired on 2026-12-29.

use super::{AppState, err};
use crate::domain::proof;
use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::sync::Arc;

/// Desktop/voice-server call contract. Bump when capture, streaming, or ASR
/// semantics change so the desktop replaces a reused stale server binary.
/// 8: the call token moved from `GET /call/token` to `$REGENT_HOME/voice-call.token`
/// (7d208ea8). A protocol-7 server still answered as current, so the App
/// reused it, read a token file it never writes, and every call was refused.
/// 9: separate screen grants and local recognition during the final pause.
/// 10: opt-in microphone turns over a live model session.
/// 11: `media` lines: pictures, GIFs, videos and 3D models to open.
/// 14: `/prove`, asked before the token and the microphone go anywhere.
/// 15: `/call/jobs`: what the background jobs of a call are doing.
pub(super) const CALL_PROTOCOL: u32 = 15;

#[derive(serde::Deserialize)]
pub(super) struct Ask {
    nonce: String,
}

/// Open to anybody: the answer says nothing about the token, and is good for
/// this one question.
pub(super) async fn prove(State(state): State<Arc<AppState>>, Query(ask): Query<Ask>) -> Response {
    if !proof::is_nonce(&ask.nonce) {
        return err(StatusCode::BAD_REQUEST, "nonce: 32 hex digits");
    }
    proof::proof(&state.address, &ask.nonce, &state.token).into_response()
}

pub(super) async fn health(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let engines = state.engines.read().await.clone();
    Json(json!({
        "engine": "regent-voice-server (rust)",
        "call_protocol": CALL_PROTOCOL,
        // Answers `/call/wake` ("Hey Regent"). An older server says nothing
        // here, and the App then leaves the microphone closed.
        "wake": true,
        "asr": engines.asr.is_some(),
        "tts": engines.tts.is_some(),
        "note": engines.note,
        "agent": *state.agent_note.read().await,
        "device": "cpu",
        "warm": engines.ready(),
        // Still ready: they are back before the first words are over.
        "resting": state.rest.resting(),
        "models_dir": std::env::var("REGENT_MODELS_DIR")
            .unwrap_or_else(|_| "tts-asr-local-models".into()),
    }))
}
