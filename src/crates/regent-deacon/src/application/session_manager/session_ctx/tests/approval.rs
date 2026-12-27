//! A live call asks before Regent changes anything.
use super::*;
use regent_kernel::contracts::questionnaire::{Answer, QuestionKind};

#[test]
fn the_card_names_the_action_and_asks_yes_or_no() {
    let q = approval_question("computer_use", "click   the \"Send\" button");
    assert!(q.id.starts_with("approve-"));
    let only = &q.questions[0];
    assert_eq!(only.kind, QuestionKind::Confirm);
    assert!(!only.allow_custom && only.required);
    assert_eq!(
        only.prompt,
        "Regent wants to use computer use: click the \"Send\" button. Allow it?"
    );
    let long = approval_question("terminal", &"x".repeat(400));
    assert!(long.questions[0].prompt.contains('…'));
    assert!(long.questions[0].prompt.len() < 220);
}

#[test]
fn only_a_yes_approves() {
    let answer = |yes: Option<bool>, cancelled: bool| QuestionnaireAnswer {
        questionnaire_id: "approve-1".to_owned(),
        answers: yes
            .map(|yes| vec![("allow".to_owned(), Answer::Confirmed { yes })])
            .unwrap_or_default(),
        cancelled,
    };
    assert!(matches!(
        approval_from_answer(&answer(Some(true), false)),
        ApprovalDecision::Approve
    ));
    let no = approval_from_answer(&answer(Some(false), false));
    assert!(matches!(no, ApprovalDecision::DenyWithFeedback(ref m) if m.contains("said no")));
    let none = approval_from_answer(&answer(None, true));
    assert!(
        matches!(none, ApprovalDecision::DenyWithFeedback(ref m) if m.contains("didn't answer"))
    );
    assert!(
        approval_from_answer(&answer(Some(true), true)).denied(),
        "a dismissed card cannot approve"
    );
}

pub(super) fn voice_call(
    cards: bool,
) -> (
    EnvGatedApprover,
    tokio::sync::mpsc::UnboundedReceiver<String>,
    Arc<Mutex<Option<ApprovalTx>>>,
) {
    let (out_tx, out_rx) = tokio::sync::mpsc::unbounded_channel();
    let pending: Arc<Mutex<Option<ApprovalTx>>> = Arc::new(Mutex::new(None));
    let sid: Arc<OnceLock<String>> = Arc::new(OnceLock::new());
    let _ = sid.set("sess_call".to_owned());
    let approver = EnvGatedApprover {
        gates: Arc::new(regent_tools::VoiceScopedApprover),
        rpc: RpcApprovalHandler {
            session_id: sid,
            out_tx,
            pending: Arc::clone(&pending),
            card_up: Mutex::default(),
            supports_questions: Arc::new(std::sync::atomic::AtomicBool::new(cards)),
            chat: None,
        },
        ask_on_card: true,
        asking: None,
    };
    (approver, out_rx, pending)
}

#[tokio::test]
async fn a_call_that_can_show_a_card_asks_and_a_yes_lets_it_act() {
    let (approver, mut out_rx, pending) = voice_call(true);
    let asked = tokio::spawn(async move { approver.request("terminal", "dir", "voice").await });
    let line = out_rx.recv().await.expect("a question went out");
    let v: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v["method"], "question.request");
    let id = v["params"]["questionnaire"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let tx = pending.lock().await.take().expect("waiting for the caller");
    let yes = QuestionnaireAnswer {
        questionnaire_id: id,
        answers: vec![("allow".to_owned(), Answer::Confirmed { yes: true })],
        cancelled: false,
    };
    let reply = crate::application::session_manager::hooks::ApprovalReply::Question(Box::new(yes));
    tx.send(reply).unwrap();
    assert!(matches!(asked.await.unwrap(), ApprovalDecision::Approve));
}

/// Owner, 2026-10-21: every answer to an open question came back "yes".
#[tokio::test]
async fn an_open_question_goes_out_with_a_box_and_returns_the_words() {
    let (approver, mut out_rx, pending) = voice_call(true);
    let asked =
        tokio::spawn(async move { approver.request("ask_user", "Which folder?", "").await });
    let v: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    assert_eq!(v["method"], "question.request");
    let card = &v["params"]["questionnaire"];
    assert_eq!(card["questions"][0]["kind"], "text");
    let typed = QuestionnaireAnswer {
        questionnaire_id: card["id"].as_str().unwrap().to_owned(),
        answers: vec![(
            "answer".to_owned(),
            Answer::Text {
                text: "npm install".to_owned(),
            },
        )],
        cancelled: false,
    };
    let tx = pending.lock().await.take().unwrap();
    tx.send(crate::application::session_manager::hooks::ApprovalReply::Question(Box::new(typed)))
        .unwrap();
    assert!(matches!(asked.await.unwrap(),
        ApprovalDecision::DenyWithFeedback(ref words) if words == "npm install"));
}

/// Owner, 2026-12-22: Auto mode was on and chat obeyed it, but every spoken
/// "open this" or "search for that" still put up a permission card.
#[tokio::test]
async fn a_call_follows_auto_mode_live_and_still_asks_real_questions() {
    let (mut approver, mut out_rx, pending) = voice_call(true);
    let asking = Arc::new(Asking::new(true, false));
    approver.asking = Some(Arc::clone(&asking));
    let approver = Arc::new(approver);
    for tool in ["control_app", "computer_use", "browser_navigate"] {
        let decision = approver.request(tool, "open example.com", "voice").await;
        assert_eq!(decision, ApprovalDecision::Approve, "{tool}");
    }
    assert!(out_rx.try_recv().is_err(), "no card while Auto mode is on");

    // The agent's own question is never answered for the caller, and turning
    // Auto mode off brings the card back mid-call.
    for (tool, on) in [("ask_user", true), ("control_app", false)] {
        asking.set(on, false);
        let call = Arc::clone(&approver);
        let asked = tokio::spawn(async move { call.request(tool, "Which one?", "").await });
        let line = out_rx.recv().await.expect("a card went out");
        assert!(line.contains("question.request"), "{tool}");
        drop(pending.lock().await.take());
        assert!(asked.await.unwrap().denied(), "{tool}: no answer is a no");
    }
}

#[tokio::test]
async fn a_call_with_no_card_still_denies() {
    let (approver, mut out_rx, _pending) = voice_call(false);
    let decision = approver.request("computer_use", "click", "voice").await;
    assert!(decision.denied());
    assert!(out_rx.try_recv().is_err(), "nothing was asked");
}

/// An instant command has no card to show, so it only runs when nothing asks.
#[test]
fn a_call_acts_unasked_only_in_auto_mode() {
    let (mut approver, _out, _pending) = voice_call(true);
    assert!(!approver.approves_alone(), "a card is asked for");
    let asking = Arc::new(Asking::new(true, false));
    approver.asking = Some(Arc::clone(&asking));
    assert!(approver.approves_alone());
    asking.set(false, false);
    assert!(!approver.approves_alone(), "turned off mid-call");

    // No card can show here: a scoped call denies, a full-control one allows.
    let (mut approver, _out, _pending) = voice_call(false);
    assert!(!approver.approves_alone());
    approver.gates = Arc::new(regent_tools::AllowAll);
    assert!(approver.approves_alone());
}

/// `tools.ask_before_final`: Auto mode covers the rest, not what can't be undone.
#[tokio::test]
async fn what_cannot_be_undone_is_asked_about_even_in_auto_mode() {
    let (mut approver, mut out_rx, pending) = voice_call(true);
    let asking = Arc::new(Asking::new(true, false));
    approver.asking = Some(Arc::clone(&asking));
    let approver = Arc::new(approver);
    // Off: Auto mode decides, as before.
    let send = "click \"Send\" (sends)";
    let decision = approver.request_final("computer_use", send, "").await;
    assert_eq!(decision, ApprovalDecision::Approve);
    assert!(!approver.asks_only_before_final());

    asking.set(true, true);
    assert!(approver.asks_only_before_final());
    let decision = approver
        .request("control_app", "open example.com", "")
        .await;
    assert_eq!(decision, ApprovalDecision::Approve);
    assert!(out_rx.try_recv().is_err(), "nothing was asked so far");
    let call = Arc::clone(&approver);
    let asked = tokio::spawn(async move { call.request_final("computer_use", send, "").await });
    let line = out_rx.recv().await.expect("a card went out");
    assert!(line.contains("Send"), "{line}");
    drop(pending.lock().await.take());
    assert!(asked.await.unwrap().denied(), "no answer is a no");
}

#[tokio::test]
async fn what_cannot_be_undone_waits_when_nobody_can_be_asked() {
    let (mut approver, _out, _pending) = voice_call(false);
    approver.gates = Arc::new(regent_tools::AllowAll);
    approver.asking = Some(Arc::new(Asking::new(true, true)));
    let decision = approver.request_final("terminal", "rm -rf x", "").await;
    assert!(
        decision
            .feedback()
            .is_some_and(|why| why.contains("undone"))
    );
}

#[tokio::test]
async fn chat_asks_before_what_cannot_be_undone_when_told_to() {
    let (call, mut out_rx, pending) = voice_call(false);
    let chat = Arc::new(ConfigGatedApprover {
        asking: Arc::new(Asking::new(true, false)),
        inner: call.rpc,
    });
    let decision = chat.request_final("terminal", "rm -rf x", "why").await;
    assert_eq!(
        decision,
        ApprovalDecision::Approve,
        "off: Auto mode decides"
    );

    chat.asking.set(true, true);
    let asking = Arc::clone(&chat);
    let asked = tokio::spawn(async move { asking.request_final("terminal", "rm -rf x", "").await });
    let line = out_rx.recv().await.expect("approval.request emitted");
    assert!(line.contains("approval.request"), "{line}");
    drop(pending.lock().await.take());
    assert!(asked.await.unwrap().denied());
    let decision = chat.request("control_app", "open", "").await;
    assert_eq!(decision, ApprovalDecision::Approve);
}
