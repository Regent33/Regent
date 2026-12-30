//! RPC permission decisions and structured questions for a single session.

use super::spelled::spell_out_all;
use super::waiting::{ApprovalReply, ApprovalTx, CardsUp, Shown};
use crate::domain::contracts::OutboundTx;
use crate::domain::entities::RpcNotification;
use async_trait::async_trait;
use regent_kernel::contracts::questionnaire::{Questionnaire, QuestionnaireAnswer, render_text};
use regent_tools::{ApprovalDecision, ApprovalHandler, DeliverySink, text_decision_to_answer};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::{Mutex, MutexGuard, oneshot};

const APPROVAL_TIMEOUT: Duration = Duration::from_secs(120);
/// A background job keeps nobody waiting: it can wait for a person instead.
const JOB_TIMEOUT: Duration = Duration::from_secs(600);
/// On a call the mic hears a yes only for a while.
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Bridges a tool approval request to the client over JSON-RPC: emits
/// `approval.request`, then blocks on a oneshot resolved by `approval.respond`
/// (deny on timeout — never proceed without an explicit yes).
pub(in crate::application::session_manager) struct RpcApprovalHandler {
    /// Filled after `Agent::new` returns (the agent generates the id).
    pub(in crate::application::session_manager) session_id: Arc<OnceLock<String>>,
    pub(in crate::application::session_manager) out_tx: OutboundTx,
    pub(in crate::application::session_manager) pending: Arc<Mutex<Option<ApprovalTx>>>,
    /// Held while a card is up. Helpers work side by side: without it a second
    /// card took the slot, and a yes meant for the first could answer it.
    pub(in crate::application::session_manager) card_up: Mutex<()>,
    /// Whether a card of this chat ever ended without an answer.
    pub(in crate::application::session_manager) lapsed: AtomicBool,
    /// The connected client declared `capabilities: ["questions"]` on
    /// `session.create`. False → a structured question is rendered as numbered
    /// text down the existing `approval.request` path, so a shipped CLI or app
    /// keeps working unchanged against a new deacon.
    pub(in crate::application::session_manager) supports_questions: Arc<AtomicBool>,
    /// The Slack, Teams… chat this session answers. It can't show the card, so
    /// it is told where the card is.
    pub(in crate::application::session_manager) chat: Option<Arc<dyn DeliverySink>>,
    pub(in crate::application::session_manager) cards_up: CardsUp,
    /// This session is a background job.
    pub(in crate::application::session_manager) job: bool,
}

impl RpcApprovalHandler {
    /// Park a oneshot in the session's single pending slot and emit `notif`,
    /// once no other card is up. Keep the guard until the reply is in.
    async fn park_and_emit(
        &self,
        method: &str,
        mut params: serde_json::Value,
    ) -> (
        (MutexGuard<'_, ()>, Shown),
        oneshot::Receiver<ApprovalReply>,
    ) {
        spell_out_all(&mut params);
        let card_up = self.card_up.lock().await;
        let (waiting, rx) = oneshot::channel();
        let card = uuid::Uuid::new_v4().to_string();
        params["card"] = json!(card);
        let question = params["questionnaire"]["id"].as_str().map(str::to_owned);
        let after_a_lapse = self.lapsed.load(Ordering::Acquire);
        *self.pending.lock().await = Some(ApprovalTx {
            card,
            question,
            after_a_lapse,
            waiting,
        });
        let shown = Shown(Arc::clone(&self.cards_up), self.sid());
        let mut up = self.cards_up.lock().unwrap_or_else(|e| e.into_inner());
        up.insert(self.sid(), params.clone());
        drop(up);
        if let Ok(line) = serde_json::to_string(&RpcNotification::new(method, params)) {
            self.out_tx.send(line).ok();
        }
        ((card_up, shown), rx)
    }

    /// Whether the connected client declared it can render a question card.
    pub(in crate::application::session_manager) fn supports_questions(&self) -> bool {
        self.supports_questions.load(Ordering::Acquire)
    }

    /// Two minutes of silence is what a chat used to get while the card waited.
    fn tell_the_chat(&self, tool: &str) {
        let Some(chat) = self.chat.clone() else {
            return;
        };
        let text = format!(
            "⏸ I need an OK before I use {tool}. Answer the card in the Regent App on its \
             computer within 2 minutes, or I'll go on without it."
        );
        tokio::spawn(async move { chat.deliver("", &text).await.ok() });
    }

    fn limit(&self) -> Duration {
        if self.job {
            JOB_TIMEOUT
        } else {
            APPROVAL_TIMEOUT
        }
    }

    fn sid(&self) -> String {
        self.session_id.get().cloned().unwrap_or_default()
    }
}

/// Waits for the card's reply. The click or the keys that gave it were for
/// Regent: they don't count as taking the computer back.
async fn answered(
    limit: Duration,
    rx: oneshot::Receiver<ApprovalReply>,
) -> Result<Result<ApprovalReply, oneshot::error::RecvError>, tokio::time::error::Elapsed> {
    let reply = tokio::time::timeout(limit, rx).await;
    if matches!(reply, Ok(Ok(_))) {
        regent_tools::infra::computer_use::human::meant_for_regent();
    }
    reply
}

impl RpcApprovalHandler {
    /// `spends` goes out with the card, so a client that says yes by itself
    /// (`--yes`) knows this one isn't its to answer.
    async fn gate(&self, tool: &str, action: &str, reason: &str, spends: bool) -> ApprovalDecision {
        let sid = self.sid();
        let mut card =
            json!({ "session_id": sid, "tool": tool, "action": action, "reason": reason });
        if spends {
            card["spends"] = json!(true);
        }
        let (_card_up, rx) = self.park_and_emit("approval.request", card).await;
        self.tell_the_chat(tool);

        match answered(self.limit(), rx).await {
            Ok(Ok(ApprovalReply::Verdict { approved: true, .. })) => ApprovalDecision::Approve,
            // A denial carrying text steers the model (gap S6) — and doubles
            // as the free-text answer channel for `ask_user`.
            Ok(Ok(ApprovalReply::Verdict {
                feedback: Some(feedback),
                ..
            })) if !feedback.trim().is_empty() => ApprovalDecision::DenyWithFeedback(feedback),
            Ok(Ok(ApprovalReply::Verdict { .. })) => ApprovalDecision::Deny,
            // A card answer arriving at a plain gate: any answer at all means
            // the human acted, so treat it as the text they gave rather than
            // stalling the turn to a timeout.
            Ok(Ok(ApprovalReply::Question(answer))) => {
                if answer.cancelled || spends {
                    ApprovalDecision::Deny
                } else {
                    ApprovalDecision::Approve
                }
            }
            _ => {
                *self.pending.lock().await = None;
                self.lapsed.store(true, Ordering::Release);
                if spends {
                    let why = "nobody answered the card. That isn't a no.";
                    return ApprovalDecision::NoAnswer(why.to_owned());
                }
                // To `ask_user` any text is the user's answer.
                if tool == "ask_user" {
                    return ApprovalDecision::Deny;
                }
                ApprovalDecision::NoAnswer(format!(
                    "nobody answered the card within {} minutes. That isn't a no.",
                    self.limit().as_secs() / 60
                ))
            }
        }
    }
}

#[async_trait]
impl ApprovalHandler for RpcApprovalHandler {
    async fn request(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.gate(tool, action, reason, false).await
    }

    async fn request_spend(&self, tool: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.gate(tool, action, reason, true).await
    }

    fn can_ask_to_spend(&self) -> bool {
        true
    }

    async fn request_structured(&self, questionnaire: &Questionnaire) -> QuestionnaireAnswer {
        // An old client never learned `question.request`; sending it one would
        // stall the turn for the full timeout with nothing on screen.
        if !self.supports_questions.load(Ordering::Acquire) {
            let decision = self
                .request("ask_user", &render_text(questionnaire), "")
                .await;
            return text_decision_to_answer(questionnaire, &decision);
        }

        let sid = self.sid();
        let (_card_up, rx) = self
            .park_and_emit(
                "question.request",
                json!({ "session_id": sid, "questionnaire": questionnaire }),
            )
            .await;

        let cancelled = || QuestionnaireAnswer {
            questionnaire_id: questionnaire.id.clone(),
            answers: Vec::new(),
            cancelled: true,
        };
        // Voice action confirmations expire closed. General forms keep their full window.
        // A job that a call began isn't the call: its question ran out too, and
        // counted as a no (owner, 2026-12-29).
        let on_call = super::super::prompt_lines::voice_session_active() && !self.job;
        let limit = match on_call && questionnaire.id.starts_with("approve-") {
            true => CALL_TIMEOUT,
            false => self.limit(),
        };
        match answered(limit, rx).await {
            // A stale card answering a newer question would put the wrong
            // words in the user's mouth — drop it and let the turn proceed
            // on "no answer".
            Ok(Ok(ApprovalReply::Question(answer)))
                if answer.questionnaire_id == questionnaire.id =>
            {
                *answer
            }
            // A client that only knows approvals still resolves the turn.
            Ok(Ok(ApprovalReply::Verdict { approved, feedback })) => text_decision_to_answer(
                questionnaire,
                &match (approved, feedback) {
                    (true, _) => ApprovalDecision::Approve,
                    (false, Some(text)) if !text.trim().is_empty() => {
                        ApprovalDecision::DenyWithFeedback(text)
                    }
                    (false, _) => ApprovalDecision::Deny,
                },
            ),
            Ok(Ok(ApprovalReply::Question(_))) => cancelled(),
            _ => {
                *self.pending.lock().await = None;
                self.lapsed.store(true, Ordering::Release);
                cancelled()
            }
        }
    }
}
