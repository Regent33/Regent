//! Token-gated call endpoints: the streamed agent turn + camera frames.

use super::{AppState, ensure_agent, err};
use crate::application::turn::early::ears;
use crate::application::turn::{TurnDeps, run_text_turn, run_turn};
use crate::infra::deacon::DeaconRpc;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::mpsc;

const MAX_TEXT_CHARS: usize = 8_000;

pub(super) fn valid_token(state: &AppState, headers: &HeaderMap) -> bool {
    let words = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    // A client that was made for OpenAI's address sends it their way.
    let bearer = words("authorization").and_then(|value| value.strip_prefix("Bearer "));
    [words("x-call-token"), bearer].contains(&Some(state.token.as_str()))
}

pub(super) async fn synced_agent(
    state: &Arc<AppState>,
) -> Result<Option<Arc<crate::infra::deacon::DeaconRpc>>, Response> {
    let Some(agent) = ensure_agent(state).await else {
        return Ok(None);
    };
    if let Some(model) = crate::infra::spawn::call_model_from(&crate::infra::spawn::regent_home())
        && let Err(error) = agent.sync_model(&model).await
    {
        return Err(err(StatusCode::BAD_GATEWAY, &error));
    }
    Ok(Some(agent))
}

#[derive(Deserialize)]
pub(super) struct TurnQuery {
    pub(super) language: Option<String>,
    /// Regent anywhere: where the caller is (see `turn::note`).
    pub(super) note: Option<String>,
    /// `1`: the caller went on before Regent answered; join these words to
    /// the ones before (see `domain::continuation`).
    continues: Option<String>,
    spoken: Option<String>,
}

/// The caller's own session, from `x-call-session`: `Ok(None)` when it names
/// none (the latest is used), `Err` when it names one this server didn't
/// start, so a caller can never reach another conversation.
pub(super) async fn named_session(
    deacon: Option<&Arc<DeaconRpc>>,
    headers: &HeaderMap,
) -> Result<Option<String>, Response> {
    let named = match headers.get("x-call-session") {
        None => None,
        Some(raw) => match raw.to_str().ok().filter(|id| !id.trim().is_empty()) {
            Some(id) => Some(id),
            None => return Err(err(StatusCode::BAD_REQUEST, "invalid call session")),
        },
    };
    match (named, deacon) {
        (Some(sid), Some(rpc)) => match rpc.caller_session(Some(sid)).await {
            Some(own) => Ok(Some(own)),
            None => Err(err(StatusCode::NOT_FOUND, "unknown call session")),
        },
        (Some(_), None) => Err(err(StatusCode::NOT_FOUND, "unknown call session")),
        (None, _) => Ok(None),
    }
}

/// The streamed call turn — token-gated (see module docs).
pub(super) async fn call_turn(
    uri: axum::http::Uri,
    State(state): State<Arc<AppState>>,
    Query(q): Query<TurnQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let deacon = match synced_agent(&state).await {
        Ok(agent) => agent,
        Err(response) => return response,
    };
    let session = match named_session(deacon.as_ref(), &headers).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    let deps = TurnDeps {
        engines: state.speech().await,
        deacon,
        agent_note: state.agent_note.read().await.clone(),
        note: q.note.clone(),
        session,
        continues: q.continues.as_deref() == Some("1"),
        last_heard: Arc::clone(&state.last_heard),
        cards: Arc::clone(&state.cards),
        ready: Arc::clone(&state.ready),
    };
    let language = q.language.filter(|l| !l.is_empty());
    let (tx, rx) = mpsc::channel::<String>(64);
    let early = deps.session.as_deref().and_then(|sid| {
        let local = ears(deps.engines.asr.as_deref()?)?;
        state.early.take(sid, language.as_deref(), &local, &body)
    });
    let verify_only = uri.path() != "/call/turn";
    let audio = body.to_vec();
    tokio::spawn(run_turn(deps, audio, language, tx, early, verify_only));
    let stream = futures::stream::unfold(rx, |mut rx| async {
        rx.recv().await.map(|line| {
            (
                Ok::<_, std::convert::Infallible>(Bytes::from(line + "\n")),
                rx,
            )
        })
    });
    (
        [(header::CONTENT_TYPE, "application/x-ndjson")],
        Body::from_stream(stream),
    )
        .into_response()
}

/// Typed Butler turn. It skips ASR only; agent session, tools, diagrams, TTS,
/// streaming, cancellation, and token security are identical to microphone
/// turns.
pub(super) async fn call_text(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TurnQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let Ok(text) = std::str::from_utf8(&body) else {
        return err(StatusCode::BAD_REQUEST, "typed message is not UTF-8");
    };
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT_CHARS {
        return err(
            StatusCode::BAD_REQUEST,
            "typed message must contain 1 to 8000 characters",
        );
    }
    let deacon = match synced_agent(&state).await {
        Ok(agent) => agent,
        Err(response) => return response,
    };
    let session = match named_session(deacon.as_ref(), &headers).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    let deps = TurnDeps {
        engines: state.speech().await,
        deacon,
        agent_note: state.agent_note.read().await.clone(),
        // Regent anywhere's typed questions carry the same note (W1 step 3).
        note: q.note,
        session,
        continues: q.continues.as_deref() == Some("1"),
        last_heard: Arc::clone(&state.last_heard),
        cards: Arc::clone(&state.cards),
        ready: Arc::clone(&state.ready),
    };
    let (tx, rx) = mpsc::channel::<String>(64);
    tokio::spawn(run_text_turn(
        deps,
        text.to_owned(),
        tx,
        q.spoken.as_deref() == Some("1"),
    ));
    let stream = futures::stream::unfold(rx, |mut rx| async {
        rx.recv().await.map(|line| {
            (
                Ok::<_, std::convert::Infallible>(Bytes::from(line + "\n")),
                rx,
            )
        })
    });
    (
        [(header::CONTENT_TYPE, "application/x-ndjson")],
        Body::from_stream(stream),
    )
        .into_response()
}

/// Begin one Butler-modal conversation. The voice server is process-scoped,
/// but session history is call-scoped so each opening gets its own rail row.
pub(super) async fn call_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    if !valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "missing or wrong call token");
    }
    let agent = match synced_agent(&state).await {
        Ok(Some(agent)) => agent,
        Ok(None) => {
            return err(
                StatusCode::SERVICE_UNAVAILABLE,
                "Butler agent is unavailable",
            );
        }
        Err(response) => return response,
    };
    state.engines.read().await.warm();
    match agent.begin_session().await {
        Some(session_id) => {
            Json(json!({"session_id": session_id, "live_model": super::live::selected()}))
                .into_response()
        }
        None => err(
            StatusCode::BAD_GATEWAY,
            "Butler could not create a conversation session",
        ),
    }
}
