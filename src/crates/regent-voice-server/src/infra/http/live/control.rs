//! Owner-triggered handshake without microphone, history, camera or tools.
use super::{socket, *};
use axum::Json;

#[derive(serde::Deserialize)]
pub(in crate::infra::http) struct Check {
    model: String,
    slot: u8,
    consent: bool,
}

pub(in crate::infra::http) async fn check(
    State(state): State<Arc<AppState>>,
    Query(req): Query<Check>,
    headers: HeaderMap,
) -> Response {
    if !call::valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "Invalid call token");
    }
    if !req.consent {
        return err(
            StatusCode::FORBIDDEN,
            "Confirm a provider connection first.",
        );
    }
    let env = read_env();
    let Ok(Some(choice)) = live::parse(value(&env, live::SETTING).unwrap_or("")) else {
        return err(StatusCode::CONFLICT, "Apply a live model first.");
    };
    if choice.model.id != req.model || choice.slot != req.slot {
        return err(
            StatusCode::CONFLICT,
            "Live selection changed. Refresh settings.",
        );
    }
    let key = match key_for(&env, &choice) {
        Ok(key) => key,
        Err(why) => return err(StatusCode::BAD_REQUEST, &why),
    };
    match timeout(Duration::from_secs(12), socket::connect(&choice, &key, &[])).await {
        Ok(Ok(mut ws)) => {
            let _ = timeout(Duration::from_millis(500), ws.close(None)).await;
            Json(json!({"connected":true, "model":choice.model.id})).into_response()
        }
        Ok(Err(msg)) => err(StatusCode::BAD_GATEWAY, socket::said(choice.model, msg)),
        Err(_) => err(
            StatusCode::GATEWAY_TIMEOUT,
            "Live voice connection timed out.",
        ),
    }
}

pub(in crate::infra::http) async fn close(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    if !call::valid_token(&state, &headers) {
        return err(StatusCode::UNAUTHORIZED, "Invalid call token");
    }
    let agent = state.deacon.read().await.clone();
    match call::named_session(agent.as_ref(), &headers).await {
        Ok(Some(sid)) => {
            state.live.end(&sid);
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(None) => err(StatusCode::BAD_REQUEST, "Live voice needs a named session."),
        Err(r) => r,
    }
}
