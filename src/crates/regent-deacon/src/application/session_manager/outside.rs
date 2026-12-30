//! What a chat that comes in over a messaging app gets from the program that
//! answers it: its tools, who approves its actions, and what it is told about
//! where it is.

use super::SessionManager;
use crate::domain::contracts::PlatformDelivery;
use crate::domain::errors::DeaconError;
use regent_tools::{
    ApprovalHandler, DeliverySink, ReactionSink, ToolCatalog, register_file_tool,
    register_message_tool, register_reaction_tool,
};
use std::sync::Arc;

/// The messaging app the conversation `key` (`slack:C1`) is in.
pub(super) fn platform_of(key: &str) -> &str {
    key.split(':').next().unwrap_or(key)
}

impl SessionManager {
    /// Installs how outside chats are answered (composition root, once the
    /// adapters are built). Idempotent: a second call is ignored.
    pub fn set_platform_delivery(&self, delivery: Arc<dyn PlatformDelivery>) {
        let _ = self.platform_delivery.set(delivery);
    }

    fn outside<'a>(&self, key: Option<&'a str>) -> Option<(&Arc<dyn PlatformDelivery>, &'a str)> {
        Some((self.platform_delivery.get()?, key?))
    }

    /// The platform sink for a keyed session, if the key names a known outbound
    /// target. `None` for local CLI sessions and unkeyed creation.
    pub(super) fn platform_sink(&self, key: Option<&str>) -> Option<Arc<dyn DeliverySink>> {
        let (delivery, key) = self.outside(key)?;
        delivery.sink_for(key)
    }

    /// The same conversation's reaction sink, when its platform has one.
    /// `None` leaves `react_to_message` out of the catalog entirely.
    fn reaction_sink(&self, key: Option<&str>) -> Option<Arc<dyn ReactionSink>> {
        let (delivery, key) = self.outside(key)?;
        delivery.reaction_sink_for(key)
    }

    /// Who answers this chat's questions about risky actions, when the chat
    /// itself can. `None`: the card in the App.
    pub(super) fn chat_approver(&self, key: Option<&str>) -> Option<Arc<dyn ApprovalHandler>> {
        let (delivery, key) = self.outside(key)?;
        delivery.approver_for(key)
    }

    pub(crate) fn new_message(&self, key: &str) {
        if let Some((delivery, key)) = self.outside(Some(key)) {
            delivery.new_message(key);
        }
    }

    pub(crate) fn asks_there(&self, key: &str) -> bool {
        self.outside(Some(key))
            .is_some_and(|(delivery, key)| delivery.asks_there(key))
    }

    pub(crate) fn decide(&self, key: &str, yes: bool) -> bool {
        self.outside(Some(key))
            .is_some_and(|(delivery, key)| delivery.decide(key, yes))
    }

    /// The tools only the owner's own conversation in a messaging app has.
    pub(super) fn register_chats_own_tools(
        &self,
        catalog: &mut ToolCatalog,
        key: Option<&str>,
    ) -> Result<(), DeaconError> {
        match self.outside(key) {
            Some((delivery, key)) => delivery.own_tools(key, catalog).map_err(DeaconError::Core),
            None => Ok(()),
        }
    }

    /// The tools that answer in `key`'s own chat; `false` when it has no chat
    /// to answer in. Files and reactions only where the platform has them: a
    /// tool that could only fail costs a schema and a disappointed person.
    pub(super) fn register_platform_sinks(
        &self,
        catalog: &mut ToolCatalog,
        key: Option<&str>,
    ) -> Result<bool, DeaconError> {
        let Some(sink) = self.platform_sink(key) else {
            return Ok(false);
        };
        register_message_tool(catalog, Arc::clone(&sink)).map_err(DeaconError::Core)?;
        if self.sends_files(key) {
            register_file_tool(catalog, sink).map_err(DeaconError::Core)?;
        }
        if let Some(reactions) = self.reaction_sink(key) {
            register_reaction_tool(catalog, reactions).map_err(DeaconError::Core)?;
        }
        Ok(true)
    }

    fn sends_files(&self, key: Option<&str>) -> bool {
        self.outside(key)
            .is_some_and(|(delivery, key)| delivery.sends_files(key))
    }

    /// Where this chat is, for the prompt. Empty for the owner's own chats.
    pub(super) fn chat_line(&self, key: Option<&str>) -> String {
        match key.map(platform_of) {
            None => String::new(),
            Some("twilio_voice") => ON_THE_PHONE.to_owned(),
            Some(_) if self.sends_files(key) => format!("{IN_A_MESSAGING_APP}{SEND_FILES}"),
            Some(_) => format!("{IN_A_MESSAGING_APP}{NO_FILES}"),
        }
    }
}

const IN_A_MESSAGING_APP: &str = "\n\nYou're reached over a messaging app, on another device. Keep \
     replies concise and chat-friendly: plain text, not markdown.";

const SEND_FILES: &str = " A path on this computer is useless to the person: they cannot open it. \
     Whenever you make a file they asked for, or they ask you to send or show one, call `send_file` \
     with its path. Only mention a path in addition to sending, never instead of it.";

const NO_FILES: &str = " Files can't be sent in this chat, and a path on this computer is useless to \
     the person. Put what matters in your message.";

const ON_THE_PHONE: &str = "\n\nYou are on a phone call: what you write is read aloud. Answer in one \
     to three short spoken sentences. No markdown, lists, links or emoji.";

#[cfg(test)]
#[path = "tests/outside.rs"]
mod tests;
