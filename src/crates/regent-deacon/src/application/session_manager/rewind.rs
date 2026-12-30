//! `/undo` and `/retry` (see `Agent::rewind`).

use super::SessionManager;
use crate::domain::errors::DeaconError;
use regent_agent::Back;
use regent_kernel::SessionId;
use std::sync::Arc;

/// What a rewind did.
#[derive(Debug, PartialEq, Eq)]
pub enum Rewind {
    /// A turn is running; nothing changed.
    Busy,
    /// The session has no such turn; nothing changed.
    NoSuchTurn,
    /// Done: the first dropped message's text.
    Done(String),
}

impl SessionManager {
    /// Drops `session_id`'s last turns. Never waits on a running turn:
    /// rewinding under it would cut history the turn is still writing.
    pub async fn rewind(&self, session_id: &SessionId, back: Back) -> Result<Rewind, DeaconError> {
        let agent = {
            let entries = self.entries.lock().await;
            let entry = entries
                .get(session_id)
                .ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))?;
            Arc::clone(&entry.agent)
        };
        let Ok(mut agent) = agent.try_lock() else {
            return Ok(Rewind::Busy);
        };
        Ok(match agent.rewind(back)? {
            Some(text) => Rewind::Done(text),
            None => Rewind::NoSuchTurn,
        })
    }
}
