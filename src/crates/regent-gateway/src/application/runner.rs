//! The gateway runner: auth first, then command dispatch (bypass commands
//! reach here even while an agent is busy), then conversation routing.
//! One running turn per session; `/stop` cancels it; busy sessions answer
//! immediately instead of silently queueing.

use crate::application::approval::{ApprovalRouter, auto_command};
use crate::application::guest::conversation_for;
use crate::domain::auth::{AuthPolicy, Role};
use crate::domain::contracts::{ConversationHandler, PlatformAdapter};
use crate::domain::entities::{
    MessageEvent, OutboundMessage, build_session_key, render_help, resolve_command,
};
use crate::domain::errors::GatewayError;
use crate::domain::gate::{NO_WORDS, admit, operators_only, pair, turn_reply};
use crate::domain::rate::RateLimiter;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

pub struct GatewayRunner {
    adapter: Arc<dyn PlatformAdapter>,
    handler: Arc<dyn ConversationHandler>,
    auth: Arc<AuthPolicy>,
    rate: Arc<RateLimiter>,
    approvals: Arc<ApprovalRouter>,
    running: Arc<Mutex<HashMap<String, CancellationToken>>>,
}

impl GatewayRunner {
    #[must_use]
    pub fn new(
        adapter: Arc<dyn PlatformAdapter>,
        handler: Arc<dyn ConversationHandler>,
        auth: Arc<AuthPolicy>,
        rate: Arc<RateLimiter>,
        approvals: Arc<ApprovalRouter>,
    ) -> Arc<Self> {
        Arc::new(Self {
            adapter,
            handler,
            auth,
            rate,
            approvals,
            running: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Main loop: pull events, dispatch each. Adapter errors back off
    /// briefly instead of busy-spinning. Ends only when the app won't have
    /// Regent any more: asking again with the same key is no use.
    pub async fn run(self: &Arc<Self>) -> Result<(), GatewayError> {
        let mut said = String::new();
        loop {
            match self.adapter.next_event().await {
                Ok(event) => {
                    said.clear();
                    self.dispatch(event).await;
                }
                Err(error @ GatewayError::Refused(_)) => return Err(error),
                Err(error) => {
                    // Once per kind of trouble: offline, this comes every 2 seconds.
                    let error = error.to_string();
                    if error != said {
                        tracing::warn!(%error, "adapter event failure; backing off");
                        said = error;
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
            }
        }
    }

    pub async fn dispatch(self: &Arc<Self>, event: MessageEvent) {
        // 1. Who is this, and may they (default deny)?
        let role = match admit(&self.auth, &self.rate, &event.user_key(), &event.text) {
            Ok(role) => role,
            Err(reply) => {
                if let Some(reply) = reply {
                    self.reply(&event, &reply).await;
                }
                return;
            }
        };
        let session_key =
            conversation_for(role, build_session_key(&event.platform, &event.chat_id));

        // 2. Slash commands resolve through the shared registry.
        // A model command (`/create`...) is a normal turn, so it falls through.
        if let Some((command, args)) = resolve_command(&event.text).filter(|(c, _)| !c.model_turn) {
            if command.operator_only && role != Role::Operator {
                self.reply(&event, &operators_only(&event.user_key())).await;
                return;
            }
            self.dispatch_command(command.name, args, &session_key, &event)
                .await;
            return;
        }

        // 3. Conversation routing — one running turn per session.
        let cancel = CancellationToken::new();
        let already_running = {
            let mut running = self.running.lock().expect("running mutex poisoned");
            if running.contains_key(&session_key) {
                true
            } else {
                running.insert(session_key.clone(), cancel.clone());
                false
            }
        };
        if already_running {
            self.reply(
                &event,
                "⏳ Still working on the previous message — /stop to interrupt.",
            )
            .await;
            return;
        }

        let this = Arc::clone(self);
        tokio::spawn(async move {
            // "Thinking" cue: refresh the platform typing indicator while the
            // turn runs, so the user sees the agent working the whole time.
            let typing = CancellationToken::new();
            spawn_typing_indicator(
                Arc::clone(&this.adapter),
                event.chat_id.clone(),
                typing.clone(),
            );

            let outcome = this.handler.handle(&session_key, &event.text, cancel).await;
            typing.cancel();
            this.running
                .lock()
                .expect("running mutex poisoned")
                .remove(&session_key);
            this.reply(&event, &turn_reply(outcome)).await;
        });
    }

    async fn dispatch_command(
        self: &Arc<Self>,
        name: &str,
        args: &str,
        session_key: &str,
        event: &MessageEvent,
    ) {
        match name {
            "help" => self.reply(event, &render_help()).await,
            "pair" => {
                self.reply(event, &pair(&self.auth, args, event.private))
                    .await;
            }
            "stop" => {
                let cancelled = self
                    .running
                    .lock()
                    .expect("running mutex poisoned")
                    .get(session_key)
                    .map(|token| token.cancel())
                    .is_some();
                let reply = if cancelled {
                    "🛑 Stopping."
                } else {
                    "Nothing is running."
                };
                self.reply(event, reply).await;
            }
            "approve" | "deny" => {
                let approved = name == "approve";
                let resolved = self.approvals.resolve(&event.chat_key(), approved);
                let reply = match (resolved, approved) {
                    (true, true) => "Approved — continuing.",
                    (true, false) => "Denied.",
                    (false, _) => "No approval is pending.",
                };
                self.reply(event, reply).await;
            }
            "new" => {
                if let Some(token) = self
                    .running
                    .lock()
                    .expect("running mutex poisoned")
                    .get(session_key)
                {
                    token.cancel();
                }
                self.handler.reset(session_key).await;
                self.reply(event, "🆕 Fresh session started.").await;
            }
            "auto" => self.reply(event, auto_command(args)).await,
            other => {
                tracing::warn!(command = other, "registry command without a runner arm");
                self.reply(event, "Command not available here.").await;
            }
        }
    }

    async fn reply(&self, event: &MessageEvent, text: &str) {
        // Most chat apps show raw markdown literally: there it is made plain.
        let mut body = match self.adapter.markdown() {
            true => text.to_owned(),
            false => crate::application::format::flatten_markdown(text),
        };
        // A turn that ends without final text (model stopped on a tool call,
        // hit the iteration cap) used to send an empty message — which the
        // platform API rejects, leaving the user in total silence AFTER the
        // work was actually done. Silence is never an acceptable reply.
        if body.trim().is_empty() {
            tracing::warn!(chat = event.chat_id, "turn produced no reply text");
            body = NO_WORDS.to_owned();
        }
        let message = OutboundMessage {
            chat_id: event.chat_id.clone(),
            text: body,
        };
        if let Err(error) = self.adapter.send(message).await {
            tracing::warn!(%error, chat = event.chat_id, "outbound send failed");
        }
    }
}

/// Fire the platform "typing"/working indicator immediately, then refresh it
/// every 4s until `cancel` fires (Telegram's typing expires after ~5s). Purely
/// best-effort — failures are ignored so the indicator never affects the turn.
fn spawn_typing_indicator(
    adapter: Arc<dyn PlatformAdapter>,
    chat_id: String,
    cancel: CancellationToken,
) {
    tokio::spawn(async move {
        loop {
            let _ = adapter.send_typing(&chat_id).await;
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(4)) => {}
                _ = cancel.cancelled() => break,
            }
        }
    });
}
