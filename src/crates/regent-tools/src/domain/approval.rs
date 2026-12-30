//! Who says yes: the approval gate every action that changes something goes
//! through, and the fixed answers a surface can give it. Split from
//! `contracts.rs` (file-size rule).

use async_trait::async_trait;
use regent_kernel::contracts::questionnaire::{
    Answer, QuestionKind, Questionnaire, QuestionnaireAnswer, parse_text_reply, render_text,
};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalDecision {
    Approve,
    Deny,
    /// Gap S6: a denial that tells the model WHY and what to do instead —
    /// the text becomes the tool result, so the model steers instead of
    /// stalling on a bare "denied".
    DenyWithFeedback(String),
    /// Nobody said anything, with what the model is told. It isn't done, but it
    /// isn't a no either: a question that ran out was logged as the owner's no.
    NoAnswer(String),
}

impl ApprovalDecision {
    /// Fail-closed: anything that is not an explicit `Approve` is a denial —
    /// new variants can never slip through an equality check as approval.
    #[must_use]
    pub fn denied(&self) -> bool {
        !matches!(self, Self::Approve)
    }

    /// The denial feedback, when the surface provided one.
    #[must_use]
    pub fn feedback(&self) -> Option<&str> {
        match self {
            Self::DenyWithFeedback(text) | Self::NoAnswer(text) => Some(text),
            _ => None,
        }
    }
}

/// Why a paid tool stops where no person can say yes.
pub(crate) const NOBODY_TO_ASK: &str = "This costs money, and nobody can be asked about it here. \
    Tell the user to ask for it in the App or an ordinary CLI chat, where they can see the price \
    first.";

/// Human approval gate for dangerous actions. The surface (CLI prompt,
/// gateway message) implements this; executors only ever see the decision.
/// Non-response is the caller's concern and must resolve to `Deny`
/// (never proceed by default).
#[async_trait]
pub trait ApprovalHandler: Send + Sync {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision;

    /// Puts a typed questionnaire in front of the human and takes a typed
    /// answer back. The default renders it as numbered text down the existing
    /// `request` path and parses the reply, so every surface that never
    /// overrides this — an old client, a chat platform with no buttons, a
    /// piped stdin — keeps working with zero code. Surfaces that can draw a
    /// real card (the deacon's RPC handler, a Telegram inline keyboard)
    /// override it.
    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        let decision = self
            .request("ask_user", &render_text(questionnaire), "")
            .await;
        text_decision_to_answer(questionnaire, &decision)
    }

    /// Asks about something that cannot be undone. The owner may want to be
    /// asked even where Auto mode lets the rest go ahead.
    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.request(tool, action, reason).await
    }

    /// Asks before money is spent. `action` names the provider, the model and
    /// the cost. Only a person's own yes counts: Auto mode and full control
    /// never answer this, and a surface with nobody to ask keeps this refusal.
    async fn request_spend(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        ApprovalDecision::DenyWithFeedback(NOBODY_TO_ASK.to_owned())
    }

    /// Asks a person, whatever Auto mode says: something read from outside may be
    /// what wants this. Refused where nobody can be asked.
    async fn request_person(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if !self.approves_alone() {
            return self.request(tool, action, reason).await;
        }
        // The one question Auto mode never answers for the owner.
        if self.can_ask_to_spend() {
            return self.request_spend(tool, action, reason).await;
        }
        ApprovalDecision::DenyWithFeedback(format!(
            "Not done. {reason} Nobody can be asked here: tell the user what you wanted to do, and \
             they can say it in their own words."
        ))
    }

    /// Whether `request_spend` reaches a person here. Where it doesn't, a paid
    /// tool stops before it sends anything, even a question about the price.
    fn can_ask_to_spend(&self) -> bool {
        false
    }

    /// Whether the owner wants to be asked about the screen only before what
    /// cannot be undone (`tools.ask_before_final`), with or without Auto mode.
    fn asks_only_before_final(&self) -> bool {
        false
    }

    /// Whether every action is approved without asking anyone. Something that
    /// runs where no card can show may only go ahead when this is true.
    fn approves_alone(&self) -> bool {
        false
    }
}

/// Folds an approval decision back into a typed answer for the text fallback.
/// A bare `Approve` is a plain "yes": it answers a confirm, and leaves any other
/// question open (`regent ask --yes` said "yes" to "1 or 2?"). A denial with
/// text is the user's actual reply.
#[must_use]
pub fn text_decision_to_answer(
    questionnaire: &Questionnaire,
    decision: &ApprovalDecision,
) -> QuestionnaireAnswer {
    let answers = match decision {
        ApprovalDecision::DenyWithFeedback(reply) => parse_text_reply(questionnaire, reply),
        ApprovalDecision::Approve => (questionnaire.questions.iter())
            .filter(|question| question.kind == QuestionKind::Confirm)
            .map(|question| (question.id.clone(), Answer::Confirmed { yes: true }))
            .collect(),
        ApprovalDecision::Deny | ApprovalDecision::NoAnswer(_) => Vec::new(),
    };
    QuestionnaireAnswer {
        questionnaire_id: questionnaire.id.clone(),
        cancelled: matches!(
            decision,
            ApprovalDecision::Deny | ApprovalDecision::NoAnswer(_)
        ),
        answers,
    }
}

/// Fail-safe default: every gated (mutating) action is denied. The named voice
/// posture below has the same behavior because a call cannot display an approval
/// prompt. Read-only screen/vision actions never reach this gate.
pub struct DenyAll;

#[async_trait]
impl ApprovalHandler for DenyAll {
    async fn request(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        ApprovalDecision::Deny
    }
}

/// Default live-voice approver. Kept as a named public contract for callers that
/// selected the old scoped voice policy; its safer v2 behavior denies every
/// mutation. Read-only screen/vision actions never reach the approval gate.
pub struct VoiceScopedApprover;

#[async_trait]
impl ApprovalHandler for VoiceScopedApprover {
    async fn request(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        // Still a denial — but one the caller can act on. A bare `Deny` left the
        // model with nothing to say beyond "the approval policy is blocking me",
        // and the opt-in that would allow it was documented only in this source
        // file. The feedback becomes the tool result, so the model can name the
        // way forward instead of apologising into a dead end.
        ApprovalDecision::DenyWithFeedback(
            "Actions that change things are denied during a hands-free call, \
             because there is no prompt the caller can answer and a misheard \
             command must not act unseen. To allow them, the caller turns on \
             Auto mode in Settings, Safety (or sets REGENT_VOICE_FULL_CONTROL=1 \
             and restarts the voice server). Tell them that, or do the \
             read-only part and say what you skipped."
                .to_owned(),
        )
    }
}

/// For something done where no card can show, a few spoken words: what would
/// be asked about is refused instead, and then the model gets the words.
pub struct Unasked(pub Arc<dyn ApprovalHandler>);

#[async_trait]
impl ApprovalHandler for Unasked {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if !self.0.approves_alone() {
            return ApprovalDecision::Deny;
        }
        self.0.request(tool, action, reason).await
    }

    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if self.0.asks_only_before_final() {
            return ApprovalDecision::Deny;
        }
        self.request(tool, action, reason).await
    }

    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        text_decision_to_answer(questionnaire, &ApprovalDecision::Deny)
    }

    fn asks_only_before_final(&self) -> bool {
        self.0.asks_only_before_final()
    }

    fn approves_alone(&self) -> bool {
        self.0.approves_alone()
    }
}

/// Approves everything. ONLY for a surface where the human is already directly
/// driving each action and there is no way to prompt: a live voice call the
/// caller has explicitly handed full control (`REGENT_VOICE_FULL_CONTROL=1`), or
/// a non-voice auto session with a human watching the surface. Never the
/// default — opt-in per surface.
pub struct AllowAll;

#[async_trait]
impl ApprovalHandler for AllowAll {
    async fn request(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        ApprovalDecision::Approve
    }

    fn approves_alone(&self) -> bool {
        true
    }
}
