//! Every yes and every no, written to the log: what kind of thing was asked, by
//! which tool, in which chat, and whether a person said so or Auto mode. What
//! exactly was to be done stays in the chat: a command or a path can be private,
//! and a log is what people send along when they ask for help.

use super::approval::{ApprovalDecision, ApprovalHandler};
use async_trait::async_trait;
use regent_kernel::contracts::questionnaire::{Questionnaire, QuestionnaireAnswer};
use std::sync::{Arc, OnceLock};

/// Everything about safety carries this name: the App and the terminal show
/// these lines on their own.
pub const SAFETY: &str = "regent::safety";

pub struct Noted {
    pub inner: Arc<dyn ApprovalHandler>,
    /// Known once the chat has its id.
    pub session: Arc<OnceLock<String>>,
}

impl Noted {
    fn note(
        &self,
        tool: &str,
        reason: &str,
        alone: bool,
        said: ApprovalDecision,
    ) -> ApprovalDecision {
        // A question to the owner is no permission.
        if tool != "ask_user" {
            let answer = if said.denied() { "no" } else { "yes" };
            let by = match said {
                ApprovalDecision::NoAnswer(_) => "nobody, the question ran out",
                _ if alone => "Auto mode",
                _ => "a person",
            };
            let session = self.session.get().map_or("", String::as_str);
            tracing::info!(target: SAFETY, tool, reason, answer, by, session, "permission");
        }
        said
    }
}

#[async_trait]
impl ApprovalHandler for Noted {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let alone = self.inner.approves_alone();
        let said = self.inner.request(tool, action, reason).await;
        self.note(tool, reason, alone, said)
    }

    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let alone = self.inner.approves_alone() && !self.inner.asks_only_before_final();
        let said = self.inner.request_final(tool, action, reason).await;
        self.note(tool, reason, alone, said)
    }

    async fn request_spend(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let said = self.inner.request_spend(tool, action, reason).await;
        self.note(tool, reason, false, said)
    }

    async fn request_person(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        let said = self.inner.request_person(tool, action, reason).await;
        self.note(tool, reason, false, said)
    }

    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        self.inner.request_structured(questionnaire).await
    }

    fn can_ask_to_spend(&self) -> bool {
        self.inner.can_ask_to_spend()
    }

    fn asks_only_before_final(&self) -> bool {
        self.inner.asks_only_before_final()
    }

    fn approves_alone(&self) -> bool {
        self.inner.approves_alone()
    }
}

#[cfg(test)]
#[path = "tests/noted.rs"]
mod tests;
