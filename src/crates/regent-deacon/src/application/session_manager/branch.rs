//! `/branch`: a copy of a chat as it is saved now, to try something else in.

use super::SessionManager;
use crate::domain::errors::DeaconError;
use regent_kernel::SessionId;

/// A branch: its id, and its name when the chat has one.
#[derive(Debug, PartialEq, Eq)]
pub struct Branch {
    pub id: SessionId,
    pub title: Option<String>,
}

impl SessionManager {
    /// Copies `session_id`'s saved history into a new chat, which opens like
    /// any earlier one (`session.resume`). Only the owner's own chats: a copy
    /// of an outside chat would lose who it was talking to.
    pub fn branch(&self, session_id: &SessionId) -> Result<Branch, DeaconError> {
        let meta = self.store.session_meta(session_id)?;
        let own = super::build::source_for(super::lifecycle::SessionKind::Chat);
        if meta.source != own && !regent_store::is_imported_source(&meta.source) {
            return Err(DeaconError::Config(format!(
                "only your own chats can be branched, not a {} one",
                meta.source
            )));
        }
        let id = SessionId::generate();
        let title = meta.title.map(|title| format!("{title} (branch)"));
        self.store.copy_session(session_id, &id, title.as_deref())?;
        self.emit_event(
            "session.created",
            serde_json::json!({ "session_id": id.to_string(), "source": meta.source }),
        );
        Ok(Branch { id, title })
    }

    /// Lets go of chats that were removed from the store, so one still open
    /// can't go on being written to.
    pub(crate) async fn forget_chats(&self, ids: &[String]) {
        let mut entries = self.entries.lock().await;
        for id in ids {
            let mut half = Some(SessionId::from_string(id.as_str()));
            while let Some(id) = half {
                entries.remove(&id);
                half = self.store.went_on_from(&id).unwrap_or_default();
            }
        }
    }
}
