//! `/call/screen`, Butler Point's share switch. Split from `call.rs`
//! (file-size rule); token-gated with the same check.

use super::call::valid_token;
use super::{AppState, err};
use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::sync::Arc;

/// A separate heartbeat per call. A closed window cannot revive or
/// revoke the other window's grant. The grant expires after ten seconds.
pub(super) async fn call_screen(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let Some(on) = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v.get("on").and_then(serde_json::Value::as_bool))
    else {
        return err(StatusCode::BAD_REQUEST, "expected a boolean screen switch");
    };
    let dir = match super::call_side::media_dir(&state, &headers).await {
        Ok(dir) => dir,
        Err(response) => return response,
    };
    let write = tokio::task::spawn_blocking(move || {
        let marker = dir.join("screen-share.on");
        if on {
            // Set the time outright: rewriting an empty file with nothing
            // leaves it as it was, and the age is all point_at reads.
            std::fs::create_dir_all(&dir)?;
            std::fs::File::options()
                .create(true)
                .write(true)
                .truncate(false)
                .open(&marker)?
                .set_modified(std::time::SystemTime::now())
        } else {
            match std::fs::remove_file(marker) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        }
    })
    .await;
    match write {
        Ok(Ok(())) => Json(json!({"ok": true, "on": on})).into_response(),
        Ok(Err(e)) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}
