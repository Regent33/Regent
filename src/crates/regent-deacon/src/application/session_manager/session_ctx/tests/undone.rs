//! What can't be undone is asked about, and a late answer counts for nothing.

use super::*;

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

/// Blind audit 2026-12-28: a yes that came after its card had ended approved
/// the next one, which deleted another folder.
#[tokio::test(start_paused = true)]
async fn after_a_card_nobody_answered_an_answer_must_name_its_own() {
    let (approver, _out, pending) = voice_call(false);
    let up = async || loop {
        if let Some(up) = pending.lock().await.take() {
            break up;
        }
        tokio::task::yield_now().await;
    };
    let yes = || ApprovalReply::Verdict {
        approved: true,
        feedback: None,
    };
    let (first, ()) = tokio::join!(approver.rpc.request("terminal", "rd cache", ""), async {
        let up = up().await;
        assert!(!up.after_a_lapse, "nothing has ended yet");
        *pending.lock().await = Some(up);
    });
    assert!(first.denied(), "nobody answered");
    let (second, ()) = tokio::join!(approver.rpc.request("terminal", "rd photos", ""), async {
        let up = up().await;
        assert!(up.after_a_lapse);
        up.send(yes()).unwrap();
    });
    assert!(!second.denied());
}
