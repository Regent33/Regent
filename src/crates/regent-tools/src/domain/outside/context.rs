//! What a conversation's context does with the record of who wrote what.
//! Split from `outside.rs` (file-size rule).

use super::{Outside, WaitingList};
use crate::domain::approval::ApprovalDecision;
use crate::domain::entities::ToolContext;
use std::sync::Arc;

impl ToolContext {
    /// This conversation's record of who wrote what.
    #[must_use]
    pub fn outside(&self) -> &Outside {
        &self.outside
    }

    /// Where saves wait when nobody can be asked on the spot.
    #[must_use]
    pub fn with_waiting_list(mut self, waiting: Arc<dyn WaitingList>) -> Self {
        self.outside = Arc::new(self.outside.with(Some(waiting), self.outside.unattended));
        self
    }

    /// A context rebuilt for the same conversation keeps its record.
    #[must_use]
    pub fn continuing(mut self, before: &Self) -> Self {
        self.outside = Arc::clone(&before.outside);
        self
    }

    /// For the review after a chat: knows what the chat knew, asks nobody.
    #[must_use]
    pub fn for_review(&self) -> Self {
        let mut ctx = self.clone();
        ctx.outside = Arc::new(self.outside.with(self.outside.waiting.clone(), true));
        ctx
    }

    /// For a job of its own: starts with a clean record, asks nobody.
    #[must_use]
    pub fn for_job(&self) -> Self {
        let mut ctx = self.clone();
        ctx.outside = Arc::new(Outside {
            waiting: self.outside.waiting.clone(),
            unattended: true,
            ..Outside::default()
        });
        ctx
    }

    /// Asks a person, even in Auto mode, and refuses where nobody can be
    /// asked: what was read from outside may be what wants this.
    pub async fn ask_person(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if !self.approval.approves_alone() {
            return self.approval.request(tool, action, reason).await;
        }
        // The one question Auto mode never answers for the owner.
        if self.approval.can_ask_to_spend() {
            return self.approval.request_spend(tool, action, reason).await;
        }
        ApprovalDecision::DenyWithFeedback(format!(
            "Not done. {reason} Nobody can be asked here: tell the user what you wanted to do, and \
             they can say it in their own words."
        ))
    }

    /// Asks about something that can't be undone. Auto mode answers for the
    /// owner only while nothing read from outside could have asked for it.
    pub async fn ask_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let from = self.outside.source_of(action);
        match from.filter(|_| self.approval.approves_alone()) {
            None => self.approval.request_final(tool, action, reason).await,
            Some(from) => {
                let reason = format!(
                    "This can't be undone ({reason}), and {from} may have asked for it, not you."
                );
                self.ask_person(tool, action, &reason).await
            }
        }
    }
}
