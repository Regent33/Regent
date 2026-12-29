//! Approval posture selection for one session.

use super::{Asking, SessionManager, env_flag};
use crate::application::session_manager::hooks::{ApprovalTx, RpcApprovalHandler};
use cards::{approval_from_answer, approval_question, ask};
use regent_kernel::contracts::questionnaire::{Questionnaire, QuestionnaireAnswer};
use regent_tools::{ApprovalDecision, ApprovalHandler};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use tokio::sync::Mutex;

#[path = "cards.rs"]
mod cards;

/// Config auto mode is checked per request so a live toggle affects open
/// sessions. `ask_user` still reaches the human: auto means skip permission
/// prompts, not answer the agent's questions with a blanket yes.
pub(super) struct ConfigGatedApprover {
    pub(super) asking: Arc<Asking>,
    pub(super) inner: RpcApprovalHandler,
}

#[async_trait::async_trait]
impl ApprovalHandler for ConfigGatedApprover {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if tool == "ask_user" {
            return ask(&self.inner, action, reason).await;
        }
        if self.asking.auto() {
            return ApprovalDecision::Approve;
        }
        self.inner.request(tool, action, reason).await
    }

    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if self.asking.before_final() {
            return self.inner.request(tool, action, reason).await;
        }
        self.request(tool, action, reason).await
    }

    /// Money is never spent on Auto mode's word.
    async fn request_spend(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.inner.request_spend(tool, action, reason).await
    }

    fn can_ask_to_spend(&self) -> bool {
        self.inner.can_ask_to_spend()
    }

    fn asks_only_before_final(&self) -> bool {
        self.asking.before_final()
    }

    /// A question is never a permission prompt, so auto mode never answers it.
    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        self.inner.request_structured(questionnaire).await
    }

    fn approves_alone(&self) -> bool {
        self.asking.auto()
    }
}

/// Env-fixed posture for tool GATES, or `None` when the RPC/config path should
/// be used. Deliberately not used for questions — see [`EnvGatedApprover`].
/// `true` alongside: a live call, whose gated actions are asked about on a
/// card wherever one can be shown (and denied where none can).
pub(super) fn env_auto_approver() -> Option<(Arc<dyn ApprovalHandler>, bool)> {
    let auto = env_flag("REGENT_AUTO_APPROVE");
    // Voice clients render question.request, never the generic approval.request.
    // Manual mode (REGENT_VOICE_AUTO_APPROVE=0) needs a card even in Auto mode.
    if env_flag("REGENT_VOICE") && (!auto || !env_flag("REGENT_VOICE_FULL_CONTROL")) {
        return Some((Arc::new(regent_tools::VoiceScopedApprover), true));
    }
    if auto {
        return Some((Arc::new(regent_tools::AllowAll), false));
    }
    None
}

/// An env-fixed posture that still lets the agent ASK. `AllowAll` used to
/// answer every `ask_user` question with a blanket "yes" — the one gap
/// `ConfigGatedApprover` had always closed — so an auto session silently
/// agreed to whatever the model proposed.
///
/// Whether a question can reach a human is not about voice-versus-not; it is
/// about whether the client on the other end can DRAW one. A desktop chat can.
/// So can Butler, because the voice server forwards `question.request` onto the
/// call's own stream and renders a tappable card. A headless auto session
/// cannot. Each says so with `capabilities` on `session.create`, and that
/// single answer is what this consults — so the same code serves all three
/// without knowing which is which.
pub(super) struct EnvGatedApprover {
    pub(super) gates: Arc<dyn ApprovalHandler>,
    pub(super) rpc: RpcApprovalHandler,
    /// A live call: a gated action is asked about on the caller's card when
    /// it can show one, instead of denied outright.
    pub(super) ask_on_card: bool,
    /// The owner's Auto mode and `tools.ask_before_final`, as in chat. A call
    /// used to ignore Auto mode, so every "open this" or "search for that"
    /// put up a card (owner, 2026-12-22). `None`: always ask.
    pub(super) asking: Option<Arc<Asking>>,
}

impl EnvGatedApprover {
    /// True when the connected client said it can render a question card.
    /// False means asking would stall the turn to its 120s timeout with
    /// nothing on screen — dead air on a call, a hang everywhere else.
    fn can_ask(&self) -> bool {
        self.rpc.supports_questions()
    }

    fn auto_on(&self) -> bool {
        self.asking.as_ref().is_some_and(|asking| asking.auto())
    }

    async fn card(&self, tool: &str, action: &str) -> ApprovalDecision {
        let card = approval_question(tool, action);
        approval_from_answer(&self.rpc.request_structured(&card).await)
    }
}

#[async_trait::async_trait]
impl ApprovalHandler for EnvGatedApprover {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if tool == "ask_user" && self.can_ask() {
            return ask(&self.rpc, action, reason).await;
        }
        if tool == "ask_user" {
            return ApprovalDecision::Deny;
        }
        if self.auto_on() {
            return ApprovalDecision::Approve;
        }
        if self.ask_on_card && self.can_ask() {
            return self.card(tool, action).await;
        }
        self.gates.request(tool, action, reason).await
    }

    async fn request_final(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if !self.asks_only_before_final() {
            return self.request(tool, action, reason).await;
        }
        if self.can_ask() {
            return self.card(tool, action).await;
        }
        ApprovalDecision::DenyWithFeedback(
            "This can't be undone, so the user wants to be asked first, and no card can be \
             shown here. It wasn't done; say what you skipped."
                .to_owned(),
        )
    }

    /// Auto mode and full control don't cover money: only a card does.
    async fn request_spend(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        if self.can_ask() {
            return self.card(tool, action).await;
        }
        regent_tools::DenyAll
            .request_spend(tool, action, reason)
            .await
    }

    fn can_ask_to_spend(&self) -> bool {
        self.can_ask()
    }

    fn asks_only_before_final(&self) -> bool {
        self.asking.as_ref().is_some_and(|on| on.before_final())
    }

    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        if self.can_ask() {
            return self.rpc.request_structured(questionnaire).await;
        }
        QuestionnaireAnswer {
            questionnaire_id: questionnaire.id.clone(),
            answers: Vec::new(),
            cancelled: true,
        }
    }

    fn approves_alone(&self) -> bool {
        let asks = self.ask_on_card && self.can_ask();
        self.auto_on() || (!asks && self.gates.approves_alone())
    }
}

impl SessionManager {
    /// Who answers for this chat, with every answer written to the log.
    pub(in crate::application::session_manager) fn approval_handler(
        &self,
        sid_cell: &Arc<OnceLock<String>>,
        approval_pending: &Arc<Mutex<Option<ApprovalTx>>>,
        key: Option<&str>,
        job: bool,
    ) -> Arc<dyn ApprovalHandler> {
        Arc::new(regent_tools::Noted {
            inner: self.approver(sid_cell, approval_pending, key, job),
            session: Arc::clone(sid_cell),
        })
    }

    /// Voice asks on the caller's card, or denies where no card can show;
    /// Auto mode, full control and non-voice auto sessions approve everything.
    /// A chat that can answer for itself is asked there.
    fn approver(
        &self,
        sid_cell: &Arc<OnceLock<String>>,
        approval_pending: &Arc<Mutex<Option<ApprovalTx>>>,
        key: Option<&str>,
        job: bool,
    ) -> Arc<dyn ApprovalHandler> {
        if let Some(chat) = self.chat_approver(key) {
            return chat;
        }
        let rpc = || RpcApprovalHandler {
            session_id: Arc::clone(sid_cell),
            out_tx: self.out_tx.clone(),
            pending: Arc::clone(approval_pending),
            card_up: Mutex::default(),
            lapsed: AtomicBool::default(),
            supports_questions: Arc::clone(&self.client_supports_questions),
            chat: self.platform_sink(key),
            cards_up: Arc::clone(&self.cards_up),
            job,
        };
        if let Some((gates, ask_on_card)) = env_auto_approver() {
            return Arc::new(EnvGatedApprover {
                gates,
                rpc: rpc(),
                ask_on_card,
                asking: env_flag("REGENT_AUTO_APPROVE").then(|| Arc::clone(&self.asking)),
            });
        }
        Arc::new(ConfigGatedApprover {
            asking: Arc::clone(&self.asking),
            inner: rpc(),
        })
    }
}

#[cfg(test)]
#[path = "tests/spending.rs"]
mod spending_tests;
#[cfg(test)]
#[path = "tests/approval.rs"]
mod tests;
