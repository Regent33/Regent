use crate::types::error::RegentError;
use crate::types::message::{ChatMessage, Role};
use std::collections::HashSet;

/// Stands in for the reply a turn never produced: an error, or Regent was
/// closed. It said "stopped", which nobody had done. Parenthetical so it reads
/// as a note about the transcript rather than as something Regent said.
pub const NO_REPLY: &str = "(no reply: this turn ended before I answered)";

/// Ends the words of an answer that was stopped half-way: by the owner, or
/// because it broke off. The model is told, and a person sees the words.
const CUT_OFF: &str = "\n\n(stopped here: ";

/// `said` as it is kept, with who stopped it.
#[must_use]
pub fn cut_off(said: &str, by_user: bool) -> String {
    let who = if by_user {
        "the user interrupted me"
    } else {
        "the answer broke off"
    };
    format!("{}{CUT_OFF}{who})", said.trim_end())
}

/// The words without that ending, and whether the owner stopped them. `None`
/// for an answer that was given to its end.
#[must_use]
pub fn split_cut_off(kept: &str) -> Option<(&str, bool)> {
    let (said, who) = kept.rsplit_once(CUT_OFF)?;
    who.ends_with(')')
        .then_some((said, who.contains("interrupted")))
}

/// Conversation history that can only be appended to in provider-legal
/// order (the alternation invariant, enforced by construction):
///
/// - first message is `user`
/// - never two `user` or two `assistant` messages in a row
/// - `tool` messages only while an assistant's tool calls are pending, and
///   each must answer exactly one pending `tool_call_id`
/// - no `user`/`assistant` message while tool calls are still unanswered
#[derive(Debug, Default, Clone)]
pub struct Transcript {
    messages: Vec<ChatMessage>,
    pending_tool_ids: HashSet<String>,
}

impl Transcript {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn messages(&self) -> &[ChatMessage] {
        &self.messages
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    #[must_use]
    pub fn pending_tool_calls(&self) -> bool {
        !self.pending_tool_ids.is_empty()
    }

    fn last_role(&self) -> Option<Role> {
        self.messages.last().map(|m| m.role)
    }

    pub fn push(&mut self, message: ChatMessage) -> Result<(), RegentError> {
        match message.role {
            Role::User => self.check_user()?,
            Role::Assistant => self.check_assistant()?,
            Role::Tool => self.check_tool(&message)?,
        }
        if message.role == Role::Assistant {
            self.pending_tool_ids = message.tool_calls.iter().map(|c| c.id.clone()).collect();
        } else if message.role == Role::Tool
            && let Some(id) = &message.tool_call_id
        {
            self.pending_tool_ids.remove(id);
        }
        self.messages.push(message);
        Ok(())
    }

    /// Recovery: close out a trailing user message left by a failed or
    /// interrupted turn (no assistant reply followed), so the next turn can
    /// push a fresh user message legally.
    ///
    /// This used to DROP the message, and that quietly cost the user their
    /// question: barging in on "make a deck about X" and typing "proceed" sent
    /// the model a transcript whose only content was "proceed", so it answered
    /// "what would you like me to proceed with?". A short assistant note in
    /// place of the reply keeps the question in context and keeps alternation
    /// legal. No-op unless the last message is a user with no tool calls
    /// pending. Returns the appended message so the caller can persist it.
    pub fn close_trailing_user(&mut self, note: &str) -> Option<ChatMessage> {
        if self.pending_tool_calls() || self.last_role() != Some(Role::User) {
            return None;
        }
        let message = ChatMessage::assistant(Some(note.to_owned()), Vec::new());
        self.push(message.clone()).ok()?;
        Some(message)
    }

    /// Recovery: the words of an answer that was stopped on its way are kept.
    pub fn close_half_said(&mut self, said: &str, by_user: bool) -> Option<ChatMessage> {
        let message = ChatMessage::assistant(Some(cut_off(said, by_user)), Vec::new());
        self.push(message.clone()).ok()?;
        Some(message)
    }

    /// Recovery: an interrupt can land *after* an assistant's tool calls are
    /// recorded but *before* their results, leaving calls pending — which makes
    /// the next user message illegal ("user message while tool calls are
    /// pending"). Answer each unanswered call with a synthetic `note` result so
    /// the turn is complete. Returns the appended tool messages (the caller
    /// persists them, so a resumed session replaying the store stays legal too).
    pub fn settle_pending_tools(&mut self, note: &str) -> Vec<ChatMessage> {
        if !self.pending_tool_calls() {
            return Vec::new();
        }
        // The pending calls belong to the most recent assistant message.
        let calls: Vec<(String, String)> = self
            .messages
            .iter()
            .rev()
            .find(|m| m.role == Role::Assistant)
            .map(|m| {
                m.tool_calls
                    .iter()
                    .filter(|c| self.pending_tool_ids.contains(&c.id))
                    .map(|c| (c.id.clone(), c.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let mut appended = Vec::new();
        for (id, name) in calls {
            let msg = ChatMessage::tool_result(id, name, note);
            if self.push(msg.clone()).is_ok() {
                appended.push(msg);
            }
        }
        appended
    }

    fn check_user(&self) -> Result<(), RegentError> {
        if self.pending_tool_calls() {
            return Err(RegentError::Transcript(
                "user message while tool calls are pending".into(),
            ));
        }
        if self.last_role() == Some(Role::User) {
            return Err(RegentError::Transcript("two user messages in a row".into()));
        }
        Ok(())
    }

    fn check_assistant(&self) -> Result<(), RegentError> {
        if self.is_empty() {
            return Err(RegentError::Transcript(
                "assistant message cannot open a conversation".into(),
            ));
        }
        if self.pending_tool_calls() {
            return Err(RegentError::Transcript(
                "assistant message while tool calls are pending".into(),
            ));
        }
        if self.last_role() == Some(Role::Assistant) {
            return Err(RegentError::Transcript(
                "two assistant messages in a row".into(),
            ));
        }
        Ok(())
    }

    fn check_tool(&self, message: &ChatMessage) -> Result<(), RegentError> {
        let id = message
            .tool_call_id
            .as_deref()
            .ok_or_else(|| RegentError::Transcript("tool message without tool_call_id".into()))?;
        if !self.pending_tool_ids.contains(id) {
            return Err(RegentError::Transcript(format!(
                "tool result for unknown/answered call id '{id}'"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
