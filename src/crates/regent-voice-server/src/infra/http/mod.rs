//! The HTTP surface:
//! - binds loopback only, and every request's Host header must be local
//!   (DNS-rebinding guard).
//! - NO wildcard CORS: only the desktop App's origins (its dev server is
//!   :3000) plus `REGENT_CALL_UI_ORIGIN` are allowed, reflected per-request.
//! - `/call/turn` and `/call/text` reach the FULL agent (auto-approved tools), so they demand
//!   the per-boot token. No route or page hands it out: any local process
//!   can ask, a sandboxed command included (sandbox critic C3). It is written
//!   to `$REGENT_HOME/voice-call.token` ([`publish_token`]), a denied read for
//!   every sandbox; the App reads it over its own IPC, and a terminal run
//!   prints the `/call#token=` link. A drive-by webpage can't forge a call.
//! - UI assets are compiled in (no filesystem serving → no path traversal).
//! - Bodies are capped (25 MB audio, 8k-char TTS input).
//!
//! Routes live in `pages` (UI/health), `audio` (OpenAI-compatible ASR/TTS),
//! and `call` (the token-gated agent turn); the Host/CORS gate in `security`.

mod ahead;
mod audio;
mod call;
mod call_side;
mod files;
mod live;
mod look;
mod pages;
mod prepare;
mod rest;
mod screen;
mod security;
#[cfg(test)]
mod tests;
mod wake;

use crate::infra::deacon::DeaconRpc;
use crate::infra::engines::Engines;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

pub use rest::{prewarm, watch};

const MAX_AUDIO_BYTES: usize = 25 * 1024 * 1024;

pub struct AppState {
    pub live: Arc<live::Calls>,
    pub early: Arc<crate::application::turn::early::EarlySpeech>,
    pub ready: Arc<crate::application::turn::ready::Ready>,
    /// Engines load in the background at boot (model files are big) and are
    /// swapped in here once ready — requests before that get the note.
    pub engines: RwLock<Engines>,
    pub deacon: RwLock<Option<Arc<DeaconRpc>>>,
    /// Agent readiness ("ready" or the reason it's off) — shown in /health.
    pub agent_note: RwLock<String>,
    /// Next moment a failed/dead agent spawn may be retried (30s cooldown so
    /// a broken setup doesn't respawn-storm, but a fixed one recovers).
    pub agent_retry_at: RwLock<Option<std::time::Instant>>,
    /// Per-boot secret embedded into the served call page; required on
    /// /call/turn. Never logged.
    pub token: String,
    /// Each call session's last words, so a caller who pauses mid-thought
    /// is heard as one request (see `domain::continuation`).
    pub last_heard: Arc<crate::domain::continuation::LastHeard>,
    /// The yes-or-no card each call session waits on, so it can be answered
    /// out loud (see `domain::spoken_answer`).
    pub cards: Arc<crate::domain::spoken_answer::PendingCards>,
    /// When someone last talked, and whether the models are away since.
    pub rest: rest::Rest,
}

impl AppState {
    /// The engines for a turn. In the first seconds after start-up they are
    /// still being read from disk, and a turn that didn't wait was answered
    /// without a voice.
    async fn speech(&self) -> Engines {
        for _ in 0..100 {
            let engines = self.engines.read().await.clone();
            if engines.note != crate::infra::local::LOADING {
                return engines;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        self.engines.read().await.clone()
    }
}

/// The live agent, (re)spawning when absent or dead. Called per turn: a
/// once-at-boot failure must not mean echo-forever (the reported bug).
pub async fn ensure_agent(state: &Arc<AppState>) -> Option<Arc<DeaconRpc>> {
    if let Some(rpc) = state.deacon.read().await.as_ref()
        && !rpc.is_dead()
    {
        return Some(Arc::clone(rpc));
    }
    let mut slot = state.deacon.write().await; // serializes concurrent spawns
    if let Some(rpc) = slot.as_ref()
        && !rpc.is_dead()
    {
        return Some(Arc::clone(rpc));
    }
    let now = std::time::Instant::now();
    {
        let retry_at = state.agent_retry_at.read().await;
        if let Some(at) = *retry_at
            && now < at
        {
            return None; // cooling down after a failed attempt
        }
    }
    match crate::infra::spawn::spawn_agent().await {
        crate::infra::spawn::AgentStatus::Ready(rpc) => {
            println!("  ✓ agent brain ready — voice runs the full agent (tools/memory)");
            *state.agent_note.write().await = "ready".into();
            *slot = Some(Arc::clone(&rpc));
            Some(rpc)
        }
        crate::infra::spawn::AgentStatus::Unavailable(reason) => {
            println!("  ⚠ agent voice off ({reason}) — retrying on a later turn");
            *state.agent_note.write().await = reason;
            *state.agent_retry_at.write().await = Some(now + std::time::Duration::from_secs(30));
            *slot = None;
            None
        }
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(pages::index))
        .route("/call", get(pages::call_page))
        .route("/ui/style.css", get(pages::style))
        .route("/ui/fonts/CHORUS-BLACK.otf", get(pages::font))
        .route("/health", get(pages::health))
        .route("/v1/models", get(pages::health))
        .route("/v1/audio/transcriptions", post(audio::transcriptions))
        .route("/v1/audio/speech", post(audio::speech))
        .route("/call/live", post(live::turn))
        .route("/call/live/ready", post(live::ready))
        .route("/call/live/check", post(live::control::check))
        .route("/call/live/close", post(live::control::close))
        .route("/call/prepare", post(prepare::prepare))
        .route("/call/turn", post(call::call_turn))
        .route("/call/verify", post(call::call_turn))
        .route("/call/text", post(call::call_text))
        .route("/call/session", post(call::call_session))
        .route("/call/frame", post(call_side::call_frame))
        .route("/call/camera", post(call_side::call_camera))
        .route("/call/file", post(files::call_file))
        .route("/call/file/look", post(files::call_file_look))
        .route("/call/file/remove", post(files::call_file_remove))
        .route("/call/screen", post(screen::call_screen))
        .route("/call/look", post(look::call_look))
        .route("/call/ahead", post(ahead::call_ahead))
        .route("/call/wake", post(wake::call_wake))
        .route("/call/words", post(wake::call_words))
        .route("/call/answer", post(call_side::call_answer))
        .layer(DefaultBodyLimit::max(MAX_AUDIO_BYTES))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            rest::uses,
        ))
        .layer(middleware::from_fn(security::security))
        .with_state(state)
}

/// Writes the per-boot call token to `$REGENT_HOME/voice-call.token`, where
/// the App reads it (over its own IPC) and nothing sandboxed can: every
/// Regent home is a denied read for the sandbox (sandbox critic C3). Never
/// served over HTTP.
pub fn publish_token(regent_home: &Path, token: &str) -> std::io::Result<PathBuf> {
    regent_kernel::paths::private_home(regent_home)?;
    let file = regent_home.join("voice-call.token");
    std::fs::write(&file, token)?;
    Ok(file)
}

/// [`publish_token`] into this process's `$REGENT_HOME`.
pub fn publish_token_here(token: &str) -> std::io::Result<PathBuf> {
    publish_token(&crate::infra::spawn::regent_home(), token)
}

fn err(status: StatusCode, msg: &str) -> Response {
    (status, axum::Json(json!({"error": msg}))).into_response()
}
