//! What the owner answers to a card or a question, handed to the turn that
//! waits for it.

use super::SessionManager;
use regent_kernel::SessionId;
use std::sync::Arc;

impl SessionManager {
    /// `feedback` (additive): deny-reason for a tool gate, or the free-text
    /// answer to an `ask_user` question. `card`: which card was answered; a
    /// yes that comes late must not count for the next one (blind audit
    /// 2026-12-28). A client from before cards had an id says none, which will
    /// do until a card has ended unanswered.
    pub async fn resolve_approval(
        &self,
        session_id: &SessionId,
        approved: bool,
        feedback: Option<String>,
        card: Option<&str>,
    ) -> bool {
        self.resolve_pending(
            session_id,
            super::hooks::ApprovalReply::Verdict { approved, feedback },
            card,
        )
        .await
    }

    /// `question.respond` — hand a typed questionnaire answer to the waiting
    /// turn. False when nothing was pending (a double submit, or a card the
    /// user answered after it timed out), which the caller reports verbatim
    /// so a second click is a visible no-op rather than a silent one.
    pub async fn resolve_question(
        &self,
        session_id: &SessionId,
        answer: regent_kernel::contracts::questionnaire::QuestionnaireAnswer,
    ) -> bool {
        self.resolve_pending(
            session_id,
            super::hooks::ApprovalReply::Question(Box::new(answer)),
            None,
        )
        .await
    }

    /// Take this session's single pending slot and resolve it. One slot serves
    /// approvals and questionnaires alike: only one thing is ever in front of
    /// the human at a time.
    async fn resolve_pending(
        &self,
        session_id: &SessionId,
        reply: super::hooks::ApprovalReply,
        card: Option<&str>,
    ) -> bool {
        let arc = {
            let entries = self.entries.lock().await;
            entries
                .get(session_id)
                .map(|e| Arc::clone(&e.approval_pending))
        };
        if let Some(arc) = arc
            && let Some(tx) = (arc.lock().await).take_if(|up| match card {
                Some(card) => card == up.card,
                None => !up.after_a_lapse,
            })
        {
            return tx.send(reply).is_ok();
        }
        false
    }
}
