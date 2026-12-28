//! What a conversation's context does with the record of who wrote what.
//! Split from `outside.rs` (file-size rule).

use super::{Outside, WaitingList};
use crate::domain::approval::ApprovalDecision;
use crate::domain::entities::ToolContext;
use crate::domain::named::same;
use std::sync::{Arc, PoisonError};

impl Outside {
    /// What the last look named to the model, by the names the screen has.
    pub(crate) fn names(&self, names: Vec<String>) {
        let names = names.iter().map(|name| same(name)).collect();
        *self.named.lock().unwrap_or_else(PoisonError::into_inner) = names;
    }

    pub(crate) fn was_named(&self, any: &[String]) -> bool {
        let named = self.named.lock().unwrap_or_else(PoisonError::into_inner);
        any.iter().any(|name| named.contains(&same(name)))
    }
}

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
        self.approval.request_person(tool, action, reason).await
    }

    /// Asks about something that can't be undone. Auto mode answers for the
    /// owner only while nothing read from outside could have asked for it.
    pub async fn ask_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.ask_final_of(tool, action, action, reason).await
    }

    /// The same, where the card says more than the thing itself: `about` is
    /// what the owner must have named for it to be their own wish.
    pub async fn ask_final_of(
        &self,
        tool: &str,
        action: &str,
        about: &str,
        reason: &str,
    ) -> ApprovalDecision {
        let from = self.outside.source_of(about);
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
