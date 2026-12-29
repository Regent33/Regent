//! Context notes: user-role text the harness adds to the requests of a
//! running session without touching its history. The Gatekeeper uses one to
//! bring `using-superpowers` into a turn (Part B). A note is request-local:
//! it is never pushed to the transcript and never persisted, so the frozen
//! system prompt and the stored conversation stay byte-for-byte what they
//! were. It rides every later request at the index it was first placed.

use super::Agent;
use regent_kernel::{ChatMessage, Picture, Role};
use std::sync::{Arc, Mutex};

/// One note: dedupe key, transcript index, text.
type Note = (String, usize, String);

/// Shared handle: the deacon keeps a clone and pushes while the agent's turn
/// (which owns the `Agent`) builds its requests. The second part is the
/// picture the running turn is about: gone when the turn ends.
#[derive(Clone, Default)]
pub struct ContextNotes(Arc<Mutex<Vec<Note>>>, Arc<Mutex<Option<Picture>>>);

impl ContextNotes {
    /// "At the next request": the slot is fixed the first time a request is
    /// built. The deliverer cannot know the index, since it does not hold
    /// the agent (a running turn does).
    pub const NEXT: usize = usize::MAX;

    /// Adds a note unless one with this key is already there. `at` is the
    /// transcript index it is inserted at, or [`Self::NEXT`].
    pub fn push_once(&self, key: &str, at: usize, text: String) -> bool {
        let mut notes = self.0.lock().unwrap();
        if notes.iter().any(|(k, ..)| k == key) {
            return false;
        }
        notes.push((key.to_owned(), at, text));
        true
    }

    /// `(index, text)` for every note, in the order added.
    #[must_use]
    pub fn snapshot(&self) -> Vec<(usize, String)> {
        let notes = self.0.lock().unwrap();
        notes.iter().map(|(_, at, t)| (*at, t.clone())).collect()
    }

    /// Sets, or with `None` takes away, the picture sent with each request of
    /// this turn.
    pub(crate) fn show(&self, picture: Option<Picture>) {
        *self.1.lock().unwrap() = picture;
    }

    pub(crate) fn picture(&self) -> Option<Picture> {
        self.1.lock().unwrap().clone()
    }

    /// The notes as they are now, for a request that may never be a turn's.
    pub(super) fn copy(&self) -> Self {
        let notes = self.0.lock().unwrap().clone();
        Self(Arc::new(Mutex::new(notes)), Arc::default())
    }

    /// Puts every note back to "at the next request". Called when the
    /// transcript is replaced by a shorter or different one (`/undo`,
    /// compaction): the recorded indexes no longer mean what they did.
    pub(crate) fn rearm(&self) {
        for note in self.0.lock().unwrap().iter_mut() {
            note.1 = Self::NEXT;
        }
    }

    /// Inserts every note into a request's messages. A [`Self::NEXT`] note
    /// takes its slot here: just before the user's current message when the
    /// request ends on one, else at the end (after tool results). A slot
    /// inside a tool run moves past the run, and one past the end clamps.
    pub(crate) fn apply(&self, messages: &mut Vec<ChatMessage>) {
        let mut notes = self.0.lock().unwrap();
        if notes.is_empty() {
            return;
        }
        let ends_on_user = messages.last().is_some_and(|m| m.role == Role::User);
        for note in notes.iter_mut().filter(|n| n.1 == Self::NEXT) {
            note.1 = messages.len() - usize::from(ends_on_user);
        }
        // A tool result must follow its call directly, so a slot that falls
        // before a result moves forward past the whole run of results.
        let slot = |at: usize| {
            let mut at = at.min(messages.len());
            while messages.get(at).is_some_and(|m| m.role == Role::Tool) {
                at += 1;
            }
            at
        };
        let mut order: Vec<(usize, &str)> =
            notes.iter().map(|n| (slot(n.1), n.2.as_str())).collect();
        order.sort_by_key(|n| n.0); // stable: same index keeps push order
        // Back to front, so an insert never moves an index still to come.
        for (at, text) in order.into_iter().rev() {
            messages.insert(at, ChatMessage::user(text));
        }
    }
}

impl Agent {
    /// A handle for adding context notes from outside the turn. The agent
    /// is locked while it runs; this is not.
    #[must_use]
    pub fn context_notes(&self) -> ContextNotes {
        self.context_notes.clone()
    }
}
