//! The call's side channels, token-gated like the turn: camera frames and
//! status, and answers tapped on a question card. Split from `call.rs` (file-size rule).

use super::call::{named_session, valid_token};
use super::{AppState, err};
use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::sync::Arc;

/// A questionnaire answer is a handful of short ids — anything larger is not
/// one, and this endpoint resumes a turn, so it is bounded like every other.
const MAX_ANSWER_BYTES: usize = 64 * 1024;
const MAX_FRAME_BYTES: usize = 5 * 1024 * 1024;
const MAX_CAMERA_BYTES: usize = 4 * 1024;
const MAX_DEVICE_CHARS: usize = 80;

pub(super) async fn media_dir(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<std::path::PathBuf, Response> {
    let home = crate::infra::spawn::regent_home();
    let agent = state.deacon.read().await.clone();
    let Some(rpc) = agent else {
        if headers.contains_key("x-call-session") {
            return Err(err(StatusCode::NOT_FOUND, "unknown call session"));
        }
        return Ok(home.join("voice"));
    };
    let id = match named_session(Some(&rpc), headers).await? {
        Some(id) => id,
        None => rpc
            .ensure_session()
            .await
            .ok_or_else(|| err(StatusCode::SERVICE_UNAVAILABLE, "no call session"))?,
    };
    regent_kernel::paths::call_camera_dir(&home, &id)
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "invalid call session"))
}

/// Camera frame from the call UI (sent every couple of seconds while the
/// caller shares camera). Token-gated like /call/turn; JPEG magic checked;
/// written in the call's own directory where the agent's
/// `camera_capture` tool picks it up while it is fresh.
pub(super) async fn call_frame(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    if body.len() > MAX_FRAME_BYTES {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "frame too large");
    }
    if !body.starts_with(&[0xff, 0xd8, 0xff]) {
        return err(StatusCode::BAD_REQUEST, "not a JPEG frame");
    }
    let dir = match media_dir(&state, &headers).await {
        Ok(p) => p,
        Err(response) => return response,
    };
    let write = tokio::task::spawn_blocking(move || {
        std::fs::create_dir_all(&dir)?;
        // Temp + rename so the camera tool never reads a torn frame.
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = dir.join(format!("camera-frame.{n}.tmp"));
        std::fs::write(&tmp, &body)?;
        std::fs::rename(&tmp, dir.join("camera-frame.jpg"))
    })
    .await;
    match write {
        Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
        Ok(Err(e)) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// `POST /call/camera` — Butler's camera state (`on` / `off` / `black`) and
/// the track's name, written to `$REGENT_HOME/voice/camera-status.json` so
/// `camera_capture` can say why there is no usable picture. The Desktop
/// repeats it every few seconds while a call runs, so a file left behind by
/// a finished call goes stale and is ignored. Token-gated like /call/frame.
pub(super) async fn call_camera(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    if body.len() > MAX_CAMERA_BYTES {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "camera status too large");
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return err(StatusCode::BAD_REQUEST, "camera status is not JSON");
    };
    let state_name = v.get("state").and_then(serde_json::Value::as_str);
    let Some(camera) = state_name.filter(|s| matches!(*s, "on" | "off" | "black")) else {
        return err(StatusCode::BAD_REQUEST, "state must be on, off or black");
    };
    let device: String = v
        .get("device")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .chars()
        .take(MAX_DEVICE_CHARS)
        .collect();
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let status = json!({"state": camera, "device": device, "at": at}).to_string();
    let dir = match media_dir(&state, &headers).await {
        Ok(p) => p,
        Err(response) => return response,
    };
    let off = camera != "on";
    let write = tokio::task::spawn_blocking(move || {
        write_status(&dir, &status)?;
        if off {
            let _ = std::fs::remove_file(dir.join("camera-frame.jpg"));
        }
        Ok::<_, std::io::Error>(())
    })
    .await;
    match write {
        Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
        Ok(Err(e)) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// Replaces `camera-status.json` in `dir` whole, so a reader never sees half
/// of one. Written to a temp file of its own first: POSTs can overlap, and a
/// shared name let one rename away the file another was still writing.
fn write_status(dir: &std::path::Path, status: &str) -> std::io::Result<()> {
    static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("camera-status.json.{n}.tmp"));
    let moved = std::fs::write(&tmp, status)
        .and_then(|()| std::fs::rename(&tmp, dir.join("camera-status.json")));
    if moved.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    moved
}

/// `POST /call/answer` — the caller tapped an option on a question card, so
/// hand the typed answer to the paused turn. Token-gated exactly like
/// `/call/turn`: this resumes an agent turn, so a drive-by page must not reach
/// it. `{"resolved": false}` means nothing was waiting (the question already
/// timed out, or a second tap raced the first), which the client shows rather
/// than silently swallowing.
pub(super) async fn call_answer(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    if body.len() > MAX_ANSWER_BYTES {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "answer too large");
    }
    let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return err(StatusCode::BAD_REQUEST, "answer is not JSON");
    };
    let Some(rpc) = state.deacon.read().await.clone() else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "no agent connected");
    };
    let named = match named_session(Some(&rpc), &headers).await {
        Ok(named) => named,
        Err(response) => return response,
    };
    // Tapped, the card is done: words said next are not for it, and must not
    // be held back as if it still waited (A7).
    state.cards.clear(named.as_deref().unwrap_or(""));
    let session = match named {
        Some(own) => Some(own),
        None => rpc.ensure_session().await,
    };
    let Some(session) = session else {
        return Json(json!({"resolved": false})).into_response();
    };
    Json(json!({"resolved": rpc.answer_question(&session, answer).await})).into_response()
}

#[cfg(test)]
#[path = "camera_tests.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "answer_tests.rs"]
mod answer_tests;
