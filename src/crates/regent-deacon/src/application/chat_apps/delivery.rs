//! How a chat with a bot is answered beside the reply itself: the agent's own
//! messages, files and reactions, its questions, and the reminders it sets.
//! Chats that came in over a web address go the webhooks' way.

use crate::domain::contracts::PlatformDelivery;
use crate::infra::webhook::WebhookPlatformDelivery;
use async_trait::async_trait;
use regent_cron::JobRepository;
use regent_gateway::{
    ApprovalRouter, ChatApprovalHandler, GatewayError, MessageEvent, OutboundMessage,
    PlatformAdapter, chat_of, for_app, proves_sender,
};
use regent_kernel::RegentError;
use regent_tools::{
    ApprovalHandler, DeliverySink, ReactionSink, ToolCatalog, register_schedule_tool,
};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a question about a risky action waits. No answer is a no.
const ANSWER_WITHIN: Duration = Duration::from_secs(120);

pub(super) struct Delivery {
    bots: HashMap<String, Arc<dyn PlatformAdapter>>,
    approvals: Arc<ApprovalRouter>,
    /// One for each chat: it remembers what was just allowed.
    approvers: Mutex<HashMap<String, Arc<ChatApprovalHandler>>>,
    jobs: Arc<dyn JobRepository>,
    web: WebhookPlatformDelivery,
}

impl Delivery {
    pub(super) fn new(
        bots: &[Arc<dyn PlatformAdapter>],
        approvals: Arc<ApprovalRouter>,
        jobs: Arc<dyn JobRepository>,
    ) -> Self {
        let named = |bot: &Arc<dyn PlatformAdapter>| (bot.platform().to_owned(), Arc::clone(bot));
        Self {
            bots: bots.iter().map(named).collect(),
            approvals,
            approvers: Mutex::default(),
            jobs,
            web: WebhookPlatformDelivery::from_env(),
        }
    }

    /// The bot of `key`'s chat, and the chat's id.
    fn bot(&self, key: &str) -> Option<BotChat> {
        let (platform, chat_id) = chat_of(key).split_once(':')?;
        Some(BotChat {
            bot: Arc::clone(self.bots.get(platform)?),
            chat_id: chat_id.to_owned(),
        })
    }

    /// Where a question about a risky action goes. In an app that takes one
    /// answer only, or can't say who is writing, nobody can say yes: there the
    /// question can't be sent, and that is a no.
    fn asked(&self, key: &str) -> Option<BotChat> {
        self.bot(key).or_else(|| {
            let (app, chat_id) = chat_of(key).split_once(':')?;
            let chat = self.web.sink_for(key).filter(|_| proves_sender(key));
            let app = app.to_owned();
            Some(BotChat {
                bot: Arc::new(WebChat { app, chat }),
                chat_id: chat_id.to_owned(),
            })
        })
    }
}

impl PlatformDelivery for Delivery {
    fn sink_for(&self, key: &str) -> Option<Arc<dyn DeliverySink>> {
        match self.bot(key) {
            Some(chat) => Some(Arc::new(chat)),
            None => self.web.sink_for(key),
        }
    }

    fn reaction_sink_for(&self, key: &str) -> Option<Arc<dyn ReactionSink>> {
        match self.bot(key) {
            Some(chat) => Some(Arc::new(chat)),
            None => self.web.reaction_sink_for(key),
        }
    }

    fn sends_files(&self, key: &str) -> bool {
        self.bot(key).is_some() || self.web.sends_files(key)
    }

    fn approver_for(&self, key: &str) -> Option<Arc<dyn ApprovalHandler>> {
        let by_web = self.bot(key).is_none();
        let BotChat { bot, chat_id } = self.asked(key)?;
        let chat = chat_of(key);
        let mut approvers = self.approvers.lock().expect("approvers poisoned");
        let approver = approvers.entry(chat.to_owned()).or_insert_with(|| {
            let approvals = Arc::clone(&self.approvals);
            let approver = ChatApprovalHandler::new(bot, approvals, chat, chat_id, ANSWER_WITHIN);
            Arc::new(match by_web {
                true => approver.answered_with("approve or deny"),
                false => approver,
            })
        });
        Some(Arc::clone(approver) as _)
    }

    fn asks_there(&self, key: &str) -> bool {
        self.bot(key).is_some() || (proves_sender(key) && self.web.sink_for(key).is_some())
    }

    fn new_message(&self, key: &str) {
        let approvers = self.approvers.lock().expect("approvers poisoned");
        if let Some(approver) = approvers.get(chat_of(key)) {
            approver.reset_grace();
        }
    }

    fn decide(&self, key: &str, yes: bool) -> bool {
        self.approvals.resolve(chat_of(key), yes)
    }

    /// A reminder set here comes back here (`schedule`). Only in Telegram: there
    /// a private chat has its person's number, so removing them also stops what
    /// they scheduled. A Discord channel doesn't say whose it is.
    fn own_tools(&self, key: &str, catalog: &mut ToolCatalog) -> Result<(), RegentError> {
        if self
            .bot(key)
            .is_none_or(|chat| chat.bot.platform() != "telegram")
        {
            return Ok(());
        }
        register_schedule_tool(
            catalog,
            Arc::clone(&self.jobs),
            Some(chat_of(key).to_owned()),
        )
    }
}

struct BotChat {
    bot: Arc<dyn PlatformAdapter>,
    chat_id: String,
}

/// A chat in an app that sends to a web address, as far as asking in it goes.
struct WebChat {
    app: String,
    chat: Option<Arc<dyn DeliverySink>>,
}

#[async_trait]
impl PlatformAdapter for WebChat {
    fn platform(&self) -> &str {
        &self.app
    }

    /// Its messages come in over the web address.
    async fn next_event(&self) -> Result<MessageEvent, GatewayError> {
        std::future::pending().await
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), GatewayError> {
        let chat = self.chat.as_ref();
        let chat = chat.ok_or_else(|| GatewayError::Transport("nobody can be asked".into()))?;
        chat.deliver("", &message.text).await.map_err(Into::into)
    }
}

fn failed(tool: &str) -> impl FnOnce(GatewayError) -> RegentError {
    let tool = tool.to_owned();
    move |error| RegentError::Tool {
        tool,
        message: error.to_string(),
    }
}

#[async_trait]
impl DeliverySink for BotChat {
    async fn deliver(&self, _target: &str, text: &str) -> Result<(), RegentError> {
        // The bot cuts a long text itself.
        for text in for_app(text, self.bot.markdown(), usize::MAX) {
            let chat_id = self.chat_id.clone();
            let sent = self.bot.send(OutboundMessage { chat_id, text }).await;
            sent.map_err(failed("send_message"))?;
        }
        Ok(())
    }

    fn targets(&self) -> Vec<String> {
        vec![format!("{}:{}", self.bot.platform(), self.chat_id)]
    }

    async fn deliver_file(&self, _: &str, path: &Path, caption: &str) -> Result<(), RegentError> {
        let sent = self.bot.send_file(&self.chat_id, path, caption).await;
        sent.map_err(failed("send_file"))
    }
}

#[async_trait]
impl ReactionSink for BotChat {
    async fn react(&self, message_id: Option<&str>, emoji: &str) -> Result<(), RegentError> {
        let sent = self.bot.react(&self.chat_id, message_id, emoji).await;
        sent.map_err(failed("react_to_message"))
    }

    fn targets(&self) -> Vec<String> {
        DeliverySink::targets(self)
    }
}
