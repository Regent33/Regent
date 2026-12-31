//! What the owner answers to a card or a question, handed to the turn that
//! waits for it.

use super::SessionManager;
use regent_kernel::SessionId;
use std::sync::Arc;

/// No session waits for this answer.
struct NobodyWaits;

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
        let card = match self.card_of(session_id, &answer.questionnaire_id).await {
            Ok(own) => own,
            Err(NobodyWaits) => return false,
        };
        let reply = super::hooks::ApprovalReply::Question(Box::new(answer));
        self.resolve_pending(session_id, reply, card.as_deref())
            .await
    }

    /// The card a question's answer is for: `None` for the chat's own, else the
    /// one of a session that works for it, like a coding task. An answer has no
    /// card's number in it, only the question's, so it counts there when exactly
    /// one session asks that question.
    async fn card_of(
        &self,
        session_id: &SessionId,
        question: &str,
    ) -> Result<Option<String>, NobodyWaits> {
        let entries = self.entries.lock().await;
        // Not where the answer is to another question than the one it waits for: a
        // tap on a job's card ended the call's own (owner, 2026-12-31).
        if let Some(own) = entries.get(session_id)
            && let Some(up) = own.approval_pending.lock().await.as_ref()
            && up.question.as_deref().is_none_or(|own| own == question)
        {
            return Ok(None);
        }
        let mut cards = Vec::new();
        for entry in entries.values() {
            let up = entry.approval_pending.lock().await;
            cards.extend(up.as_ref().and_then(|up| {
                let same = up.question.as_deref() == Some(question);
                same.then(|| up.card.clone())
            }));
        }
        match (cards.pop(), cards.is_empty()) {
            (Some(card), true) => Ok(Some(card)),
            _ => Err(NobodyWaits),
        }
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
        // A card has a number nobody can guess, so it says itself who waits: a
        // coding task asks from a session of its own, and its chat answered for
        // it. No such yes ever arrived (benchmark, 2026-12-28).
        let waiting: Vec<_> = {
            let entries = self.entries.lock().await;
            let slot = |entry: &super::SessionEntry| Arc::clone(&entry.approval_pending);
            match card {
                Some(_) => entries.values().map(slot).collect(),
                None => entries.get(session_id).map(slot).into_iter().collect(),
            }
        };
        for slot in waiting {
            let up = slot.lock().await.take_if(|up| match card {
                Some(card) => card == up.card,
                None => !up.after_a_lapse,
            });
            if let Some(up) = up {
                return up.send(reply).is_ok();
            }
        }
        false
    }
}
