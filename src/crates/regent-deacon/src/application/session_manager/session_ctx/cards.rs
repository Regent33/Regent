//! The cards a session puts in front of the user: a permission, or an open
//! question. Split from `approval.rs` (file-size rule).

use super::RpcApprovalHandler;
use regent_kernel::contracts::questionnaire::{
    Answer, Question, QuestionKind, Questionnaire, QuestionnaireAnswer, describe_answer,
};
use regent_tools::{ApprovalDecision, ApprovalHandler};

/// As much of a command as a card can hold. What is left out is counted.
const FITS: usize = 20_000;

/// The card a call shows before Regent changes anything: what it wants to do,
/// and yes or no. Required, with no free-text row: it is a permission, not a
/// conversation. It shows all of it: cut at 140 letters, a yes covered what
/// nobody had seen. The voice reads out only the start (voice-server).
pub(super) fn approval_question(tool: &str, action: &str) -> Questionnaire {
    // Arguments have no line breaks of their own, and the spaces in a program say
    // what belongs together.
    let action = match action.trim() {
        args if args.starts_with("{\"") => args.to_owned(),
        words => words.split_whitespace().collect::<Vec<_>>().join(" "),
    };
    let mut shown: String = action.chars().take(FITS).collect();
    let left = action.chars().count().saturating_sub(FITS);
    if left > 0 {
        shown += &format!("… and {left} more letters that don't fit here");
    }
    // A connector's tool: the app first, that is what they know it by.
    let what = match tool.split_once("__") {
        Some((app, tool)) => format!("{app} ({tool})").replace('_', " "),
        None => tool.replace('_', " "),
    };
    let prompt = match (tool, shown.is_empty()) {
        (_, true) => format!("Regent wants to use {what}. Allow it?"),
        // "Regent wants to use regent" says nothing.
        ("regent", _) => format!("Regent asks: {shown}. Allow it?"),
        _ => format!("Regent wants to use {what}: {shown}. Allow it?"),
    };
    Questionnaire {
        id: format!("approve-{}", uuid::Uuid::new_v4().simple()),
        questions: vec![Question {
            id: "allow".to_owned(),
            prompt,
            header: Some("Permission".to_owned()),
            kind: QuestionKind::Confirm,
            options: Vec::new(),
            allow_custom: false,
            required: true,
        }],
    }
}

/// An open `ask_user` question, as a card with a box to type (or say) the
/// answer in. Sent as a permission it got Approve and Deny buttons, so every
/// answer went back as "yes" and the model asked again (owner, 2026-10-21).
pub(super) async fn ask(
    rpc: &RpcApprovalHandler,
    question: &str,
    context: &str,
) -> ApprovalDecision {
    if !rpc.supports_questions() {
        return rpc.request("ask_user", question, context).await;
    }
    let card = open_question(question);
    let answer = rpc.request_structured(&card).await;
    if answer.cancelled {
        return ApprovalDecision::Deny;
    }
    match answer.get("answer") {
        None | Some(Answer::Skipped) => ApprovalDecision::Deny,
        Some(given) => {
            ApprovalDecision::DenyWithFeedback(describe_answer(&card.questions[0], given))
        }
    }
}

pub(super) fn open_question(question: &str) -> Questionnaire {
    Questionnaire {
        id: format!("ask-{}", uuid::Uuid::new_v4().simple()),
        questions: vec![Question {
            id: "answer".to_owned(),
            prompt: question.to_owned(),
            header: None,
            kind: QuestionKind::Text,
            options: Vec::new(),
            allow_custom: false,
            required: false,
        }],
    }
}

/// Only a "yes" approves. No answer (dismissed, timed out, the call ended)
/// is a denial, said so the model can tell the caller what it skipped.
pub(super) fn approval_from_answer(answer: &QuestionnaireAnswer) -> ApprovalDecision {
    match answer.get("allow") {
        Some(Answer::Confirmed { yes: true }) if !answer.cancelled => ApprovalDecision::Approve,
        _ if answer.cancelled => ApprovalDecision::NoAnswer(
            "The caller didn't answer the permission card, so it wasn't done. Say \
             what you skipped; ask again only if they still want it."
                .to_owned(),
        ),
        _ => ApprovalDecision::DenyWithFeedback(
            "The caller said no. Don't do it; say what you skipped.".to_owned(),
        ),
    }
}
