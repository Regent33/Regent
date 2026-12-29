//! Part B delivery: Jev said this request is software work, so the
//! `using-superpowers` skill joins the session as a context note. The note
//! rides the agent's requests (never its transcript or the store) and is
//! added once per session.

use super::SessionManager;
use regent_agent::ContextNotes;
use regent_kernel::SessionId;

const KEY: &str = "using-superpowers";
const HEAD: &str = "[Regent context: how to work on this request]\n\n";

impl SessionManager {
    /// Hands the skill to the session's agent for its next model round. The
    /// agent may be mid-turn (its lock held), so this goes through the
    /// handle. The library is asked, not a second copy of the text, so a
    /// user's own `using-superpowers` skill wins as it does everywhere.
    pub(super) async fn deliver_superpowers(&self, sid: &SessionId) {
        let skill = match self.skills.view(KEY) {
            Ok(skill) => skill,
            Err(error) => {
                tracing::warn!(%error, "using-superpowers not available; turn goes on without it");
                return;
            }
        };
        let notes = {
            let entries = self.entries.lock().await;
            entries.get(sid).map(|e| e.context_notes.clone())
        };
        if let Some(notes) = notes {
            notes.push_once(KEY, ContextNotes::NEXT, format!("{HEAD}{}", skill.body));
        }
    }
}
