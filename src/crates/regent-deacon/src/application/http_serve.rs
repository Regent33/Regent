//! Wires the HTTP listener to the session manager and serves it. The
//! `SessionChatService` is the `ChatService` impl the router calls: a request
//! either resumes the given session or starts a fresh one, then runs the turn.

use crate::application::session_manager::SessionManager;
use crate::domain::config::HttpConfig;
use crate::domain::errors::DeaconError;
use crate::infra::http_listener::{ChatReply, ChatService, router};
use crate::infra::{discord_interactions, webhook};
use async_trait::async_trait;
use axum::Router;
use regent_gateway::{AuthPolicy, QueueGate, RateLimiter, Seen};
use regent_kernel::SessionId;
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct SessionChatService {
    sessions: Arc<SessionManager>,
}

#[async_trait]
impl ChatService for SessionChatService {
    async fn chat(
        &self,
        session: Option<String>,
        message: String,
    ) -> Result<ChatReply, DeaconError> {
        let message = regent_tools::infra::key_tool::keep_keys_back(&message);
        let sid = match session {
            Some(s) => {
                self.sessions
                    .resume_session(SessionId::from_string(&s))
                    .await?
            }
            None => self.sessions.create_session().await?,
        };
        // Background-task results ride the next real turn on ANY surface —
        // same injection the JSON-RPC prompt.submit path does, including
        // confirming delivery only once the turn has actually produced a reply.
        self.sessions.owner_says(&sid, &message).await;
        let (message, pending_jobs) = crate::application::background_task_tool::wrap_prompt(
            &self.sessions.jobs(),
            &expand(&message),
        );
        if self.sessions.jobs().may_be_from_outside(&pending_jobs) {
            let report = self.sessions.heard(&sid, "a background job", &message);
            report.await;
        }
        let reply = self.sessions.run_turn(&sid, &message).await?;
        self.sessions.jobs().mark_delivered(&pending_jobs);
        Ok(ChatReply {
            session: sid.to_string(),
            reply,
        })
    }

    async fn chat_keyed(
        &self,
        conversation_key: &str,
        message: String,
    ) -> Result<ChatReply, DeaconError> {
        let message = regent_tools::infra::key_tool::keep_keys_back(&message);
        self.sessions.new_message(conversation_key);
        let sid = self.sessions.ensure_keyed_session(conversation_key).await?;
        // No background-job updates here: jobs are the owner's own, and an
        // outside chat may be a room full of people.
        let message = if regent_gateway::is_guest(conversation_key) {
            message
        } else {
            self.sessions.owner_says(&sid, &message).await;
            expand(&message)
        };
        let reply = self.sessions.run_turn(&sid, &message).await?;
        Ok(ChatReply {
            session: sid.to_string(),
            reply,
        })
    }

    async fn stop(&self, conversation_key: &str) -> bool {
        self.sessions.stop_keyed(conversation_key).await
    }

    fn asks_there(&self, conversation_key: &str) -> bool {
        self.sessions.asks_there(conversation_key)
    }

    fn decide(&self, conversation_key: &str, yes: bool) -> bool {
        self.sessions.decide(conversation_key, yes)
    }

    async fn start_over(&self, conversation_key: &str) -> Result<(), DeaconError> {
        self.sessions.stop_keyed(conversation_key).await;
        self.sessions
            .fresh_keyed_session(conversation_key)
            .await
            .map(drop)
    }
}

/// `/create` typed in a webhook, Discord or REST message becomes its
/// instruction. The sender is untrusted, so `/learn` and `/init` (durable
/// instructions for the owner) pass through as plain text.
fn expand(message: &str) -> String {
    regent_agent::rewrite_command(message, false).unwrap_or_else(|| message.to_owned())
}

/// The shortest bearer token the listener starts with. A turn on `/v1/chat` is
/// the owner's, and nothing slows down guessing.
const MIN_TOKEN: usize = 16;

/// Binds the HTTP listener and serves it in the background. Deny-by-default:
/// returns a config error (and the caller skips serving) without a bearer token
/// that can't be guessed, so the REST surface is never exposed unauthenticated.
pub async fn spawn_http_listener(
    sessions: Arc<SessionManager>,
    cfg: &HttpConfig,
) -> Result<(), DeaconError> {
    let service = chat_service(&sessions);
    let rest = rest_routes(&service, cfg)?;
    let home = regent_home();
    let auth = Arc::new(AuthPolicy::stored(&home));
    let (outside, platforms) = outside_routes(&service, &auth, &home);
    if !platforms.is_empty() {
        // Let keyed platform sessions deliver the agent's send_message/send_file
        // back to the platform (replies still go via the webhook handler).
        sessions.set_platform_delivery(Arc::new(webhook::WebhookPlatformDelivery::from_env()));
    }
    listen(&cfg.bind, rest.merge(outside)).await?;
    Ok(())
}

/// The way a message from outside reaches a session.
pub(crate) fn chat_service(sessions: &Arc<SessionManager>) -> Arc<dyn ChatService> {
    let sessions = Arc::clone(sessions);
    Arc::new(SessionChatService { sessions })
}

/// `/v1/chat`, for programs that hold the token.
pub(crate) fn rest_routes(
    service: &Arc<dyn ChatService>,
    cfg: &HttpConfig,
) -> Result<Router, DeaconError> {
    if cfg.token.trim().len() < MIN_TOKEN {
        return Err(DeaconError::Config(format!(
            "http.enabled needs an http.token of at least {MIN_TOKEN} characters: whoever has it can use Regent as you"
        )));
    }
    Ok(router(Arc::clone(service), cfg.token.clone()))
}

/// The addresses the messaging apps send to, for those whose keys are present
/// in the env, and their names. Every request is checked by its platform's
/// signature, then by who wrote it: default-deny, an unknown sender's only
/// capability is redeeming a pairing code (W1.1/P0-001). Webhooks and Discord
/// interactions share one per-user rate limit (REGENT_MESSAGES_PER_MIN), one cap
/// on pending turns (REGENT_MAX_PENDING_PER_CHAT) and one memory of what came
/// in already, kept in `home`.
pub(crate) fn outside_routes(
    service: &Arc<dyn ChatService>,
    auth: &Arc<AuthPolicy>,
    home: &Path,
) -> (Router, Vec<String>) {
    let rate = Arc::new(RateLimiter::from_env());
    let queue = Arc::new(QueueGate::from_env());
    let seen = Arc::new(Seen::stored(home));
    let mut app = Router::new();

    let registry = webhook::registry_from_env();
    let mut platforms: Vec<_> = registry.keys().cloned().collect();
    if !platforms.is_empty() {
        app = app.merge(webhook::router(
            registry,
            Arc::clone(service),
            Arc::clone(auth),
            Arc::clone(&rate),
            Arc::clone(&queue),
            Arc::clone(&seen),
        ));
    }
    // Discord interactions (slash commands) — separate sync-response route.
    if let Ok(public_key) = std::env::var("DISCORD_PUBLIC_KEY")
        && !public_key.is_empty()
    {
        app = app.merge(discord_interactions::router(
            public_key,
            Arc::clone(service),
            Arc::clone(auth),
            rate,
            queue,
            seen,
        ));
        platforms.push("discord".to_owned());
    }
    platforms.sort_unstable();
    tracing::info!(?platforms, "messaging apps with a web address of their own");
    (app, platforms)
}

/// Serves `app` at `bind` in the background.
pub(crate) async fn listen(bind: &str, app: Router) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(bind, "http listener enabled");
    tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            tracing::error!(%error, "http listener stopped");
        }
    });
    Ok(())
}

/// Resolve `$REGENT_HOME` (the dir the store/graph and `.env` live in), falling
/// back to `~/.regent`. The shared auth snapshot is persisted here.
pub(crate) fn regent_home() -> PathBuf {
    if let Ok(custom) = std::env::var("REGENT_HOME") {
        return PathBuf::from(custom);
    }
    let base = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    PathBuf::from(base).join(".regent")
}

#[cfg(test)]
#[path = "tests/http_serve.rs"]
mod tests;
