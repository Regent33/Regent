//! Platform webhook ingress (P5). One generic `POST /webhook/{platform}` route
//! serves every `WebhookAdapter`: verify the platform signature → parse events →
//! run a turn → deliver the reply via the platform's API. Adapters are built
//! from environment secrets (loaded from `$REGENT_HOME/.env`); only platforms
//! whose secrets are present are registered.
//!
//! The webhook is acknowledged immediately (a 200) and the turn + reply run in
//! the background, the shape push platforms expect.

use crate::domain::contracts::PlatformDelivery;
use crate::infra::chat_commands::command;
use crate::infra::http_listener::ChatService;
use async_trait::async_trait;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use regent_gateway::{
    AuthPolicy, GatewayError, MessageEvent, OutboundMessage, QueueGate, RateLimiter, Role, Seen,
    SyncReply, WebhookAdapter, WebhookFileSender, WebhookReactor, WebhookRequest, admit, chat_of,
    conversation_for, for_app, is_since, turn_reply,
};
use regent_kernel::RegentError;
use regent_tools::{DeliverySink, ReactionSink};
use std::collections::HashMap;
use std::sync::Arc;

/// Reply sent when a conversation already has its cap of turns pending —
/// no NEW turn runs, but ones already admitted are unaffected.
const QUEUE_FULL_MSG: &str =
    "⏳ Still working through earlier messages here — try again in a moment.";

mod delivery;
mod inbound;
mod last_inbound;
mod registry;
mod registry_ext;
pub use delivery::WebhookPlatformDelivery;
use delivery::say;
use inbound::handle;
use registry::{Registry, delivery_registry_from_env};
pub use registry::{file_senders_from_env, reactors_from_env, registry_from_env};

#[derive(Clone)]
struct WebhookState {
    registry: Arc<Registry>,
    service: Arc<dyn ChatService>,
    client: reqwest::Client,
    /// Per-user authorization (default-deny + pairing), shared with the gateway
    /// plane via `$REGENT_HOME/gateway-auth.json`.
    auth: Arc<AuthPolicy>,
    /// Per-user inbound rate limit (W2.4), shared with the gateway plane.
    rate: Arc<RateLimiter>,
    /// Per-conversation pending-turn cap — bounds a burst (e.g. a busy group
    /// chat) instead of spawning one blocked task per message with no ceiling.
    queue: Arc<QueueGate>,
    /// What came in already: nothing counts twice.
    seen: Arc<Seen>,
}

/// Router serving `/webhook/{platform}`: `POST` for events, `GET` for the
/// echostr endpoint-verification handshake (WeChat/WeCom).
pub fn router(
    registry: Registry,
    service: Arc<dyn ChatService>,
    auth: Arc<AuthPolicy>,
    rate: Arc<RateLimiter>,
    queue: Arc<QueueGate>,
    seen: Arc<Seen>,
) -> Router {
    let state = WebhookState {
        registry: Arc::new(registry),
        service,
        client: reqwest::Client::new(),
        auth,
        rate,
        queue,
        seen,
    };
    Router::new()
        .route("/webhook/{platform}", post(handle).get(handle_get))
        .with_state(state)
}

/// `GET /webhook/{platform}` — the URL-verification handshake. The adapter
/// signs the query and returns the challenge to echo as `text/plain`.
async fn handle_get(
    State(state): State<WebhookState>,
    Path(platform): Path<String>,
    uri: axum::http::Uri,
) -> Response {
    let Some(adapter) = state.registry.get(&platform).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match adapter.verify_get(uri.query().unwrap_or_default()) {
        Some(echo) => (StatusCode::OK, echo).into_response(),
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

#[cfg(test)]
mod tests;
