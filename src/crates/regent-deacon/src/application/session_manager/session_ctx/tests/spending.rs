//! Money is spent on a person's own yes, whatever Auto mode says, and a chat
//! that can't show the card hears where it is.
use super::tests::voice_call;
use super::*;
use crate::application::session_manager::hooks::ApprovalReply;
use regent_tools::ApprovalDecision;

const CLIP: &str = "maker/film-1 on OpenRouter: 6-second video, costs about $1.20";

fn verdict(approved: bool) -> ApprovalReply {
    ApprovalReply::Verdict {
        approved,
        feedback: None,
    }
}

#[tokio::test]
async fn chat_asks_before_spending_even_in_auto_mode() {
    let stray = QuestionnaireAnswer {
        questionnaire_id: "an older card".to_owned(),
        answers: Vec::new(),
        cancelled: false,
    };
    for (reply, approves) in [
        (verdict(true), true),
        (verdict(false), false),
        (ApprovalReply::Question(Box::new(stray)), false),
    ] {
        let (call, mut out_rx, pending) = voice_call(false);
        let chat = ConfigGatedApprover {
            asking: Arc::new(Asking::new(true, false)),
            inner: call.rpc,
        };
        assert!(chat.can_ask_to_spend());
        let decision = chat.request("video_generation", CLIP, "").await;
        assert_eq!(decision, ApprovalDecision::Approve, "Auto mode is on");
        let asked =
            tokio::spawn(async move { chat.request_spend("video_generation", CLIP, "why").await });
        let line = out_rx.recv().await.expect("a card went out");
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["method"], "approval.request");
        assert_eq!(
            v["params"]["spends"], true,
            "for clients that say yes alone"
        );
        assert!(v["params"]["action"].as_str().unwrap().contains("$1.20"));
        pending.lock().await.take().unwrap().send(reply).unwrap();
        assert_eq!(!asked.await.unwrap().denied(), approves);
    }
}

#[tokio::test]
async fn a_call_shows_the_price_or_spends_nothing() {
    let (mut approver, mut out_rx, pending) = voice_call(true);
    approver.gates = Arc::new(regent_tools::AllowAll);
    approver.asking = Some(Arc::new(Asking::new(true, false)));
    let asked =
        tokio::spawn(async move { approver.request_spend("video_generation", CLIP, "").await });
    let line = out_rx.recv().await.expect("a card went out");
    assert!(line.contains("question.request") && line.contains("$1.20"));
    drop(pending.lock().await.take());
    assert!(asked.await.unwrap().denied(), "no answer is a no");

    let (mut approver, mut out_rx, _pending) = voice_call(false);
    approver.gates = Arc::new(regent_tools::AllowAll);
    approver.asking = Some(Arc::new(Asking::new(true, false)));
    assert!(!approver.can_ask_to_spend());
    let decision = approver.request_spend("video_generation", CLIP, "").await;
    assert!(decision.feedback().unwrap().contains("costs money"));
    assert!(out_rx.try_recv().is_err(), "nothing was asked");
}

/// Helpers work side by side and share this session's one slot for an answer.
#[tokio::test]
async fn two_helpers_asking_at_once_are_answered_one_by_one() {
    let (call, mut out_rx, pending) = voice_call(false);
    let person = Arc::new(call.rpc);
    let ask = |what: &'static str| {
        let person = Arc::clone(&person);
        tokio::spawn(async move { person.request_spend("image_generation", what, "").await })
    };
    let cheap = ask("one picture, about $0.04");
    assert!(out_rx.recv().await.unwrap().contains("$0.04"));
    let dear = ask("one film, about $4.00");
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    assert!(
        out_rx.try_recv().is_err(),
        "the second waits for the first answer"
    );
    let answer = async |approved| {
        let waiting = pending.lock().await.take().expect("a card is up");
        waiting.send(verdict(approved)).unwrap();
    };
    answer(true).await;
    assert_eq!(cheap.await.unwrap(), ApprovalDecision::Approve);
    assert!(out_rx.recv().await.unwrap().contains("$4.00"));
    answer(false).await;
    assert!(
        dear.await.unwrap().denied(),
        "a yes covers only its own card"
    );
}

/// A chat app that writes down what it is told.
struct Told(tokio::sync::mpsc::UnboundedSender<String>);

#[async_trait::async_trait]
impl regent_tools::DeliverySink for Told {
    async fn deliver(&self, _: &str, text: &str) -> Result<(), regent_kernel::RegentError> {
        self.0.send(text.to_owned()).ok();
        Ok(())
    }

    fn targets(&self) -> Vec<String> {
        Vec::new()
    }
}

/// A Slack chat can't show the card, and used to hear nothing for two minutes.
#[tokio::test]
async fn a_chat_app_is_told_where_the_card_is() {
    let (mut call, mut out_rx, pending) = voice_call(false);
    let (tell, mut told) = tokio::sync::mpsc::unbounded_channel();
    call.rpc.chat = Some(Arc::new(Told(tell)));
    let asked = tokio::spawn(async move { call.rpc.request("terminal", "dir", "").await });
    out_rx.recv().await.expect("a card went out");
    let text = told.recv().await.expect("the chat was told");
    assert!(
        text.contains("terminal") && text.contains("Regent App"),
        "{text}"
    );
    let waiting = pending.lock().await.take().expect("a card is up");
    waiting.send(verdict(true)).unwrap();
    assert_eq!(asked.await.unwrap(), ApprovalDecision::Approve);
}
