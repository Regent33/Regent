//! A chat with a bot, as a session of the engine.

use crate::domain::errors::DeaconError;
use crate::infra::http_listener::ChatService;
use async_trait::async_trait;
use regent_gateway::ConversationHandler;
use regent_kernel::RegentError;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

pub(super) struct Chats {
    service: Arc<dyn ChatService>,
}

impl Chats {
    pub(super) fn new(service: Arc<dyn ChatService>) -> Self {
        Self { service }
    }
}

fn plain(error: DeaconError) -> RegentError {
    match error {
        DeaconError::Core(error) => error,
        other => RegentError::Config(other.to_string()),
    }
}

#[async_trait]
impl ConversationHandler for Chats {
    async fn handle(
        &self,
        session_key: &str,
        text: &str,
        cancel: CancellationToken,
    ) -> Result<String, RegentError> {
        let turn = self.service.chat_keyed(session_key, text.to_owned());
        tokio::pin!(turn);
        // `/stop` may come before the turn has anything to stop: ask until it
        // has ended.
        let stop = async {
            cancel.cancelled().await;
            loop {
                self.service.stop(session_key).await;
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        tokio::select! {
            done = &mut turn => done.map(|chat| chat.reply).map_err(plain),
            () = stop => unreachable!("asks until the turn has ended"),
        }
    }

    async fn reset(&self, session_key: &str) {
        if let Err(error) = self.service.start_over(session_key).await {
            tracing::warn!(%error, "could not start a new chat");
        }
    }
}
