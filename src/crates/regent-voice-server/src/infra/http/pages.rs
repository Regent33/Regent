//! Compiled-in UI assets and /health.

use super::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::header;
use axum::response::{Html, IntoResponse};
use serde_json::json;
use std::sync::Arc;

const INDEX_HTML: &str = include_str!("../../../ui/index.html");
const CALL_HTML: &str = include_str!("../../../ui/call.html");
const STYLE_CSS: &str = include_str!("../../../ui/style.css");
const FONT: &[u8] = include_bytes!("../../../ui/fonts/CHORUS-BLACK.otf");

/// Desktop/voice-server call contract. Bump when capture, streaming, or ASR
/// semantics change so the desktop replaces a reused stale server binary.
/// 8: the call token moved from `GET /call/token` to `$REGENT_HOME/voice-call.token`
/// (7d208ea8). A protocol-7 server still answered as current, so the App
/// reused it, read a token file it never writes, and every call was refused.
/// 9: separate screen grants and local recognition during the final pause.
/// 10: opt-in microphone turns over a live model session.
/// 11: `media` lines: pictures, GIFs, videos and 3D models to open.
pub(super) const CALL_PROTOCOL: u32 = 13;

pub(super) async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

/// The page carries no token (sandbox critic C3): it reads `#token=` from its
/// own URL, which a terminal run of the server prints.
pub(super) async fn call_page() -> Html<&'static str> {
    Html(CALL_HTML)
}

pub(super) async fn style() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css")], STYLE_CSS)
}

pub(super) async fn font() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "font/otf")], FONT)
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
