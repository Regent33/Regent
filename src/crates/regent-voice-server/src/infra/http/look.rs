//! `/call/look`, Regent anywhere's look-ahead. On Ctrl + Alt down the App asks
//! the agent to read the screen at once, so by the time the question has been
//! spoken and transcribed, the turn already has it (one model round trip and
//! most of the vision wait saved). Token-gated like /call/screen; the agent
//! runs only allowlisted reads this way (`session.prefetch`).

use super::call::valid_token;
use super::{AppState, ensure_agent, err};
use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

/// Where the pointer is on the overlay, and the overlay's size (CSS pixels).
#[derive(Debug, Deserialize)]
pub struct Look {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub(super) async fn call_look(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let Ok(look) = serde_json::from_slice::<Look>(&body) else {
        return err(StatusCode::BAD_REQUEST, "expected {x, y, width, height}");
    };
    let Some(rpc) = ensure_agent(&state).await else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "the agent is not running");
    };
    let sid = match super::call::named_session(Some(&rpc), &headers).await {
        Ok(Some(own)) => Some(own),
        Ok(None) => rpc.ensure_session().await,
        Err(response) => return response,
    };
    let Some(sid) = sid else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "no call session");
    };
    let args = json!({"action": "screenshot", "question": look_question(&look)});
    let params = json!({"session_id": sid, "tool": "computer_use", "args": args});
    match rpc
        .call("session.prefetch", params, Duration::from_secs(5))
        .await
    {
        Some(reply) if reply.get("result").is_some() => Json(json!({"ok": true})).into_response(),
        _ => err(StatusCode::BAD_GATEWAY, "the agent did not start the look"),
    }
}

/// What the vision model is asked before the question is known: the area by
/// the pointer first, placed as a share of the screen (the screenshot's own
/// pixels are not the overlay's).
#[must_use]
pub fn look_question(look: &Look) -> String {
    let share = |v: f64, max: f64| {
        if max > 0.0 {
            (v / max * 100.0).round().clamp(0.0, 100.0) as u32
        } else {
            50
        }
    };
    format!(
        "They are about to ask about something on this screen near their pointer, about {}% \
         across and {}% down. Describe that area first: the app or page, its exact visible \
         text, controls, and anything selected. Then the rest of the screen in one line.",
        share(look.x, look.width),
        share(look.y, look.height)
    )
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
