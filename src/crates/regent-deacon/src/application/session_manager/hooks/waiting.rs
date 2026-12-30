//! What a session waits on while a card is up, and who hears the answer. Split
//! from `approval.rs` (file-size rule).

use regent_kernel::contracts::questionnaire::QuestionnaireAnswer;
use std::sync::Arc;
use tokio::sync::oneshot;

/// What resolves a parked request. One slot serves both because only one thing
/// can be in front of the human at a time — a questionnaire carries ALL its
/// questions, so "1 of 3" is a stepper inside one request, not three of them.
#[derive(Debug)]
pub(in crate::application::session_manager) enum ApprovalReply {
    /// `approval.respond` — the verdict plus optional free text: deny-feedback
    /// for a tool gate (gap S6), or the answer to a plain `ask_user` (gap T4).
    Verdict {
        approved: bool,
        feedback: Option<String>,
    },
    /// `question.respond` — a typed answer to a structured questionnaire.
    Question(Box<QuestionnaireAnswer>),
}

/// The card that is up, and who waits for its answer.
pub(in crate::application::session_manager) struct ApprovalTx {
    pub(in crate::application::session_manager) card: String,
    /// The number of the question on it, when it is one.
    pub(in crate::application::session_manager) question: Option<String>,
    /// An earlier card ended without an answer, which may still come.
    pub(in crate::application::session_manager) after_a_lapse: bool,
    pub(super) waiting: oneshot::Sender<ApprovalReply>,
}

impl ApprovalTx {
    pub(in crate::application::session_manager) fn send(
        self,
        reply: ApprovalReply,
    ) -> Result<(), ApprovalReply> {
        self.waiting.send(reply)
    }
}

/// The card each session has up now, as it was sent: the list of jobs shows it,
/// so a client that has another chat open can show and answer it.
pub(in crate::application::session_manager) type CardsUp =
    Arc<std::sync::Mutex<std::collections::HashMap<String, serde_json::Value>>>;

/// Takes the card out of [`CardsUp`] however the wait for it ends.
pub(super) struct Shown(pub(super) CardsUp, pub(super) String);

impl Drop for Shown {
    fn drop(&mut self) {
        let mut up = self.0.lock().unwrap_or_else(|e| e.into_inner());
        up.remove(&self.1);
    }
}
