//! `/call/file`: a picture or file dropped, pasted or picked on a call. It
//! waits for the call's next request (see `infra::deacon::files`). With a live
//! model on the line, `/call/file/look` brings the same picture as a small
//! JPEG, which that model sees itself. Token-gated like the turn, and only for
//! a call this server started.

use super::call::{named_session, valid_token};
use super::{AppState, err};
use crate::infra::deacon::DeaconRpc;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Deserialize)]
pub(super) struct Named {
    name: String,
}

async fn caller(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(Arc<DeaconRpc>, String), Response> {
    if !valid_token(state, headers) {
        return Err(err(StatusCode::UNAUTHORIZED, "missing or wrong call token"));
    }
    let agent = state.deacon.read().await.clone();
    match (named_session(agent.as_ref(), headers).await?, agent) {
        (Some(session), Some(agent)) => Ok((agent, session)),
        _ => Err(err(StatusCode::BAD_REQUEST, "call session required")),
    }
}

pub(super) async fn call_file(
    State(state): State<Arc<AppState>>,
    Query(Named { name }): Query<Named>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let (agent, session) = match caller(&state, &headers).await {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    match agent.hand_file(&session, &name, &body).await {
        Ok(()) => Json(json!({"ok": true})).into_response(),
        Err(why) => err(StatusCode::BAD_REQUEST, &why),
    }
}

/// Alibaba takes 256 KB as base64, the smallest limit of them all.
const MOST_LOOK: usize = 190 * 1024;

pub(super) async fn call_file_look(
    State(state): State<Arc<AppState>>,
    Query(Named { name }): Query<Named>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let (_, session) = match caller(&state, &headers).await {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    if body.len() > MOST_LOOK || !body.starts_with(&[0xff, 0xd8, 0xff]) {
        return err(StatusCode::BAD_REQUEST, "expected a small JPEG");
    }
    state.live.show(&session, name, body.to_vec());
    Json(json!({"ok": true})).into_response()
}

pub(super) async fn call_file_remove(
    State(state): State<Arc<AppState>>,
    Query(Named { name }): Query<Named>,
    headers: HeaderMap,
) -> Response {
    let (agent, session) = match caller(&state, &headers).await {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    agent.take_file_back(&session, &name);
    state.live.hide(&session, &name);
    Json(json!({"ok": true})).into_response()
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
