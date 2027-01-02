//! What a conversation's context does with the record of who wrote what.
//! Split from `outside.rs` (file-size rule).

use super::{Outside, WaitingList};
use crate::domain::approval::ApprovalDecision;
use crate::domain::entities::ToolContext;
use crate::domain::named::same;
use crate::domain::view::View;
use regent_kernel::Picture;
use std::path::Path;
use std::sync::{Arc, MutexGuard, PoisonError};

impl Outside {
    /// Their last message as they wrote it; `None` where nobody writes, such as
    /// in a job.
    #[must_use]
    pub fn message(&self) -> Option<String> {
        Some(self.known().message.clone()).filter(|words| !words.trim().is_empty())
    }

    /// Leaves a picture for the agent to send. Whatever is written on it counts
    /// as read from outside, also what no text reader found.
    pub fn hand_over(&self, from: &'static str, picture: Picture) {
        self.read(from, "");
        *self.picture() = Some(picture);
    }

    /// The same for one that Regent made of the project's own page, which loads
    /// nothing from elsewhere but its libraries: nothing outside was read.
    pub fn show(&self, picture: Picture) {
        *self.picture() = Some(picture);
    }

    /// Every place from here on is one in this picture; `None`: on the screen.
    pub fn look_through(&self, view: Option<View>) {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner) = view;
    }

    #[must_use]
    pub fn view(&self) -> Option<View> {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The picture a tool left, once.
    #[must_use]
    pub fn take_picture(&self) -> Option<Picture> {
        self.picture().take()
    }

    fn picture(&self) -> MutexGuard<'_, Option<Picture>> {
        let slot = self.picture.lock();
        slot.unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// A file that wasn't there before: what is in it is this conversation's.
    pub(crate) fn has_made(&self, file: &Path) {
        self.known().made.push(file.to_owned());
    }

    pub(crate) fn made(&self, file: &Path) -> bool {
        self.known().made.iter().any(|made| made == file)
    }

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
        let from = self.outside.asked_by(about);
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
