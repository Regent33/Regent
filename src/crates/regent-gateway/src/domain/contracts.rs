use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
pub use crate::domain::webhook_adapter::{WebhookAdapter, WebhookFileSender, WebhookReactor};
pub use crate::domain::wire::{SendAuth, SendBody, SendRequest, SyncReply, WebhookRequest};
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// One messaging platform (Telegram, webhook, …). Pull model: the runner
/// loops on `next_event`. Adapters normalize platform payloads into
/// [`MessageEvent`] and never see routing/auth logic.
#[async_trait]
pub trait PlatformAdapter: Send + Sync {
    fn platform(&self) -> &str;

    /// Whether the app shows markdown; elsewhere answers go out as plain text.
    fn markdown(&self) -> bool {
        false
    }

    /// Blocks until the next inbound message arrives.
    async fn next_event(&self) -> Result<MessageEvent, GatewayError>;

    async fn send(&self, message: OutboundMessage) -> Result<(), GatewayError>;

    /// A question that is answered with `/approve` or `/deny`. An app with
    /// buttons puts them under it; the words work everywhere.
    async fn ask(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        self.send(message).await
    }

    /// Upload a local file to `chat_id` with an optional caption. Declines
    /// unless the platform has an upload path.
    async fn send_file(
        &self,
        _chat_id: &str,
        _path: &Path,
        _caption: &str,
    ) -> Result<(), GatewayError> {
        Err(GatewayError::Transport(format!(
            "file attachments are not supported on {}",
            self.platform()
        )))
    }

    /// Put an emoji reaction on a message in `chat_id`. `message_id` is
    /// `None` for "the message that started this turn" — the adapter resolves
    /// it from the last inbound message it saw in that chat, because the
    /// platform's own message id never leaves the adapter.
    ///
    /// Declines unless the platform has them: the model is told in words
    /// rather than silently doing nothing.
    async fn react(
        &self,
        _chat_id: &str,
        _message_id: Option<&str>,
        _emoji: &str,
    ) -> Result<(), GatewayError> {
        Err(GatewayError::Transport(format!(
            "{} has no message reactions",
            self.platform()
        )))
    }

    /// Show a transient "typing"/working indicator in `chat_id` (the chat-native
    /// "thinking" cue while a turn runs). Best-effort; defaults to a no-op so
    /// platforms without one are unaffected. The runner refreshes it on a timer.
    async fn send_typing(&self, _chat_id: &str) -> Result<(), GatewayError> {
        Ok(())
    }
}

/// The agent side of the gateway, kept behind a contract so the runner is
/// testable without models. One implementation maps session keys to
/// per-conversation agents.
#[async_trait]
pub trait ConversationHandler: Send + Sync {
    /// Runs one turn for the session; `cancel` is fired by `/stop`.
    async fn handle(
        &self,
        session_key: &str,
        text: &str,
        cancel: CancellationToken,
    ) -> Result<String, RegentError>;

    /// `/new` — drop the session so the next message starts fresh.
    async fn reset(&self, session_key: &str);
}
