//! `/undo` and `/retry` (W2): drop a session's last turns, in the store and
//! here. What's left is reloaded exactly as a resume would, so a compressed
//! or half-finished history comes back legal.

use super::Agent;
use crate::domain::prompts::ends_a_turn;
use regent_kernel::{RegentError, Role};
use std::sync::atomic::Ordering;

/// How far [`Agent::rewind`] goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    /// This many turns.
    Turns(usize),
    /// To the turn this stored user message started.
    To(i64),
    /// The last turn, when its message holds these words. For one that was sent
    /// and isn't among the rows the App knows: the chat was shortened since, or
    /// a command was written out.
    Newest(String),
}

impl Agent {
    /// Drops the last turns: each one's user message and everything after it.
    /// Returns the first dropped message's text; `None` when the session has
    /// no such turn, and nothing changed.
    pub fn rewind(&mut self, back: Back) -> Result<Option<String>, RegentError> {
        let stored = self.store.get_conversation(&self.session_id)?;
        // A turn starts at a user message.
        let starts: Vec<_> = stored
            .iter()
            .filter(|s| s.message.role == Role::User)
            .filter(|s| !s.message.content.as_deref().is_some_and(ends_a_turn))
            .collect();
        let first = match back {
            Back::Turns(turns) => starts
                .len()
                .checked_sub(turns.max(1))
                .and_then(|i| starts.get(i)),
            Back::To(id) => starts.iter().find(|s| s.id == id),
            Back::Newest(words) => starts.last().filter(|s| {
                let said = s.message.content.as_deref().unwrap_or_default();
                said.contains(&words)
            }),
        };
        let Some(first) = first else {
            return Ok(None);
        };
        let text = first.message.content.clone().unwrap_or_default();
        self.store
            .truncate_conversation(&self.session_id, first.id)?;
        (self.transcript, _) = super::resume::load_transcript(&self.store, &self.session_id)?;
        let len = self.transcript.messages().len();
        self.reviewed_len.fetch_min(len, Ordering::AcqRel);
        self.review_scheduled_len.fetch_min(len, Ordering::AcqRel);
        self.prefetched.clear();
        // A note recorded at an index of the longer history would now sit in
        // the wrong place (or inside a tool run).
        self.context_notes.rearm();
        Ok(Some(text))
    }
}
