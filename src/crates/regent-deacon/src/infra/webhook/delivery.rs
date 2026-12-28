//! Outbound delivery for webhook chats: the shared reqwest send, the
//! per-platform delivery adapter, and the session sink. Split from
//! `webhook.rs` (file-size rule).

use super::*;

/// Says `text` in `chat_id`, the way that app shows it and in as many messages
/// as it takes.
pub(super) async fn say(
    client: &reqwest::Client,
    adapter: &dyn WebhookAdapter,
    chat_id: &str,
    text: &str,
) -> Result<(), GatewayError> {
    for text in for_app(text, adapter.markdown(), adapter.max_text()) {
        // Before it is sent: the report of it can be faster than the answer.
        if adapter.hears_itself() {
            super::last_inbound::said(adapter.platform(), chat_id, &text);
        }
        let chat_id = chat_id.to_owned();
        let message = OutboundMessage { chat_id, text };
        regent_gateway::deliver(client, &adapter.send_request(&message)).await?;
    }
    Ok(())
}

/// Routes a keyed platform session's `send_message`/`send_file` back to the
/// platform's API. Built from env (adapters are stateless, so reconstructing
/// them here rather than sharing the router's registry is cheap and keeps the
/// router signature untouched).
pub struct WebhookPlatformDelivery {
    pub(in crate::infra::webhook) adapters: Registry,
    pub(in crate::infra::webhook) file_senders: HashMap<String, Arc<dyn WebhookFileSender>>,
    pub(in crate::infra::webhook) reactors: HashMap<String, Arc<dyn WebhookReactor>>,
    pub(in crate::infra::webhook) client: reqwest::Client,
}

impl WebhookPlatformDelivery {
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            // Outbound only — no inbound verification here, so use the registry
            // variant that doesn't spawn a duplicate Google Chat JWKS refresher.
            adapters: delivery_registry_from_env(),
            file_senders: file_senders_from_env(),
            reactors: reactors_from_env(),
            client: reqwest::Client::new(),
        }
    }
}

impl PlatformDelivery for WebhookPlatformDelivery {
    fn sink_for(&self, conversation_key: &str) -> Option<Arc<dyn DeliverySink>> {
        let (platform, chat_id) = chat_of(conversation_key).split_once(':')?;
        // An app that takes its one answer in the reply itself can't be written to.
        let adapter = self.adapters.get(platform).filter(|a| !a.sync_reply())?;
        Some(Arc::new(WebhookDelivery {
            platform: platform.to_owned(),
            chat_id: chat_id.to_owned(),
            adapter: Arc::clone(adapter),
            file_sender: self.file_senders.get(platform).cloned(),
            client: self.client.clone(),
        }))
    }

    fn sends_files(&self, conversation_key: &str) -> bool {
        let platform = conversation_key.split(':').next().unwrap_or_default();
        self.file_senders.contains_key(platform)
    }

    /// Only the platforms with a real reaction API answer here, so
    /// `react_to_message` never enters a catalog where every call would fail.
    fn reaction_sink_for(&self, conversation_key: &str) -> Option<Arc<dyn ReactionSink>> {
        let (platform, chat_id) = chat_of(conversation_key).split_once(':')?;
        let reactor = self.reactors.get(platform)?;
        Some(Arc::new(WebhookReaction {
            platform: platform.to_owned(),
            chat_id: chat_id.to_owned(),
            reactor: Arc::clone(reactor),
            client: self.client.clone(),
        }))
    }
}

/// One platform conversation's reaction sink. Separate from [`WebhookDelivery`]
/// because the deacon hands the two tools different objects, and a session on a
/// platform that delivers but cannot react must get the first without the
/// second.
pub(super) struct WebhookReaction {
    platform: String,
    chat_id: String,
    reactor: Arc<dyn WebhookReactor>,
    client: reqwest::Client,
}

#[async_trait]
impl ReactionSink for WebhookReaction {
    async fn react(&self, message_id: Option<&str>, emoji: &str) -> Result<(), RegentError> {
        // No explicit id means "the message that started this turn", which for
        // a webhook platform is whatever the ingress route last recorded — the
        // adapters are rebuilt per delivery and so remember nothing themselves.
        let remembered = match message_id {
            Some(_) => None,
            None => super::last_inbound::latest(&self.platform, &self.chat_id),
        };
        let target = message_id.or(remembered.as_deref());
        self.reactor
            .react(&self.client, &self.chat_id, target, emoji)
            .await
            .map_err(|e| RegentError::Tool {
                tool: "react_to_message".into(),
                message: e.to_string(),
            })
    }

    fn targets(&self) -> Vec<String> {
        vec![format!("{}:{}", self.platform, self.chat_id)]
    }
}

/// One platform conversation's outbound sink: text via the adapter's
/// `send_request`, files via its [`WebhookFileSender`] (when it has one).
pub(super) struct WebhookDelivery {
    platform: String,
    chat_id: String,
    adapter: Arc<dyn WebhookAdapter>,
    file_sender: Option<Arc<dyn WebhookFileSender>>,
    client: reqwest::Client,
}

#[async_trait]
impl DeliverySink for WebhookDelivery {
    async fn deliver(&self, _target: &str, text: &str) -> Result<(), RegentError> {
        let sent = say(&self.client, self.adapter.as_ref(), &self.chat_id, text).await;
        sent.map_err(|e| RegentError::Tool {
            tool: "send_message".into(),
            message: e.to_string(),
        })
    }

    fn targets(&self) -> Vec<String> {
        vec![format!("{}:{}", self.platform, self.chat_id)]
    }

    async fn deliver_file(
        &self,
        _target: &str,
        path: &std::path::Path,
        caption: &str,
    ) -> Result<(), RegentError> {
        match &self.file_sender {
            Some(sender) => sender
                .send_file(&self.client, &self.chat_id, path, caption)
                .await
                .map_err(|e| RegentError::Tool {
                    tool: "send_file".into(),
                    message: e.to_string(),
                }),
            None => Err(RegentError::Tool {
                tool: "send_file".into(),
                message: format!("file upload is not supported on {}", self.platform),
            }),
        }
    }
}
