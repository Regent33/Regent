//! `/call/prepare`: what was said so far, sent while they may still be talking.
//! It is heard on this computer, for `/call/turn` to use when nothing more is
//! said. When it sounds like all of it, in words and in voice, the agent starts
//! on the answer (`turn::ready`): no tool runs and nothing is heard before the
//! turn itself.

use super::call::{TurnQuery, named_session, valid_token};
use super::{AppState, err};
use crate::application::turn::early::{ears, fades};
use crate::domain::all_said::{all_said, more_to_come};
use crate::domain::wake::request;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A listener slower than this is asked once, at the pause.
const QUICK: Duration = Duration::from_millis(250);

/// `complete`: it is all said, so a shorter pause will do. `more`: they only
/// stopped to think. `again`: asking while they still talk is quick enough to
/// help.
pub(super) async fn prepare(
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
        Ok(Some(session)) => session,
        Ok(None) => return err(StatusCode::BAD_REQUEST, "call session required"),
        Err(response) => return response,
    };
    let engines = state.engines.read().await.clone();
    let began = Instant::now();
    engines.warm();
    let hosted = engines.asr.as_ref().is_some_and(|a| a.hosted_active());
    let local = engines.asr.as_deref().and_then(ears);
    let told = local.and_then(|local| {
        let sid = session.clone();
        state.early.start(sid, q.language, local, body.to_vec())
    });
    let Some(told) = told else {
        return StatusCode::NO_CONTENT.into_response();
    };
    let Ok(heard) = told.await else {
        return StatusCode::NO_CONTENT.into_response();
    };
    // A hosted listener hears the turn itself, and may hear it otherwise: then
    // an answer to these words would be wasted. How they sound still tells
    // whether it is their turn.
    let counts = !hosted || state.ready.alike();
    // The same words again keep the marks they had.
    let heard = state.ready.as_asked(&session, request(heard));
    let complete = all_said(&heard);
    // Half a question often reads like a whole one, and each request ahead is
    // paid for: while the voice goes on, 7 in 10 were wasted, and 1 in 8 once
    // it fades (38 spoken questions, 2026-12-24).
    if complete
        && counts
        && fades(&body)
        && let Some(agent) = agent
    {
        let note = q.note.as_deref();
        state.ready.begin(agent, engines.tts, session, &heard, note);
    }
    let again = began.elapsed() < QUICK;
    let more = more_to_come(&heard);
    Json(json!({"complete": complete, "again": again, "more": more})).into_response()
}

#[cfg(test)]
#[path = "prepare_tests.rs"]
mod tests;
