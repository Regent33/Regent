//! What is heard while a permission card waits (A7). Split from `listen.rs`
//! (file-size rule).
use super::*;
use crate::domain::spoken_answer::PendingCards;
use crate::infra::deacon::{DeaconRpc, fake};
use crate::infra::engines::AsrEngine;
use serde_json::Value;
use std::sync::Arc;

/// The mic hears exactly these words.
struct Hears(String);

impl AsrEngine for Hears {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok(self.0.clone())
    }
}

const PROMPT: &str = "Regent wants to click at (1, 2). Allow it?";

/// Call session `s1` with a confirm card up, as `run_agent_turn` leaves it.
async fn card_up() -> (
    Arc<DeaconRpc>,
    mpsc::UnboundedReceiver<String>,
    Arc<PendingCards>,
) {
    let (rpc, mut seen) = fake::deacon();
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1"));
    assert_eq!(seen.recv().await.as_deref(), Some("session.create"));
    let cards = Arc::new(PendingCards::default());
    cards.put(
        "s1",
        &json!({"id": "approve-1", "questions": [
            {"id": "allow", "kind": "confirm", "prompt": PROMPT}]}),
        "",
    );
    (rpc, seen, cards)
}

/// Session `s1`'s turn, its mic hearing `heard`.
fn deps(rpc: &Arc<DeaconRpc>, cards: &Arc<PendingCards>, heard: &str) -> TurnDeps {
    TurnDeps {
        engines: Engines {
            asr: Some(Arc::new(Hears(heard.to_owned()))),
            ..Engines::default()
        },
        deacon: Some(Arc::clone(rpc)),
        agent_note: String::new(),
        note: None,
        session: Some("s1".to_owned()),
        continues: false,
        last_heard: Arc::default(),
        cards: Arc::clone(cards),
        ready: Arc::default(),
    }
}

/// Says `heard` into the call. Returns what streams back, up to the first
/// `heard` line (a new turn began) or the end of the stream.
async fn say(rpc: &Arc<DeaconRpc>, cards: &Arc<PendingCards>, heard: &str) -> Vec<Value> {
    let (tx, rx) = mpsc::channel(64);
    tokio::spawn(run_turn(
        deps(rpc, cards, heard),
        Vec::new(),
        None,
        tx,
        None,
        false,
    ));
    until_heard(rx).await
}

/// Types `text` into the call, as [`say`].
async fn type_in(rpc: &Arc<DeaconRpc>, cards: &Arc<PendingCards>, text: &str) -> Vec<Value> {
    let (tx, rx) = mpsc::channel(64);
    tokio::spawn(run_text_turn(
        deps(rpc, cards, ""),
        text.to_owned(),
        tx,
        false,
    ));
    until_heard(rx).await
}

async fn until_heard(mut rx: mpsc::Receiver<String>) -> Vec<Value> {
    let mut lines = Vec::new();
    while let Some(line) = rx.recv().await {
        let line: Value = serde_json::from_str(&line).unwrap();
        let began = line.get("heard").is_some();
        lines.push(line);
        if began {
            break;
        }
    }
    lines
}

/// The deacon methods called so far.
fn called(seen: &mut mpsc::UnboundedReceiver<String>) -> Vec<String> {
    std::iter::from_fn(|| seen.try_recv().ok()).collect()
}

/// The words went to the model, which stops the turn before them.
async fn a_turn_began(seen: &mut mpsc::UnboundedReceiver<String>) {
    for expected in ["turn.instant", "turn.interrupt"] {
        let next = tokio::time::timeout(Duration::from_secs(5), seen.recv()).await;
        assert_eq!(next.unwrap().as_deref(), Some(expected));
    }
}

/// The one line a held card sends: Regent's echo, or words that wait.
fn held(reason: &str) -> Vec<Value> {
    vec![json!({"noise": {"reason": reason}})]
}

#[tokio::test]
async fn echo_during_a_card_keeps_the_card() {
    let (rpc, mut seen, cards) = card_up().await;
    // Regent's prompt back through the mic, whole or in part, and a short
    // misheard fragment that is no answer at all.
    for (heard, reason) in [
        (PROMPT, "card_echo"),
        ("Regent wants to click", "card_echo"),
        ("a lot of it", "card_waits"),
    ] {
        assert_eq!(say(&rpc, &cards, heard).await, held(reason), "{heard}");
    }
    assert!(called(&mut seen).is_empty(), "no turn.interrupt, no prompt");
    // The card is still up: a clear yes answers it.
    let lines = say(&rpc, &cards, "Yes.").await;
    assert_eq!(
        lines,
        [json!({"answered": {"kind": "confirmed", "yes": true}})]
    );
    assert_eq!(called(&mut seen), ["question.respond"]);
    // Answered while the prompt still played: the rest of it starts nothing.
    assert_eq!(say(&rpc, &cards, "Allow it?").await, held("card_echo"));
    // The owner's "yes" again starts nothing either (A7 N4).
    assert_eq!(say(&rpc, &cards, "Yes.").await, held("card_echo"));
    assert!(called(&mut seen).is_empty(), "the approved turn runs on");
}

#[tokio::test]
async fn a_real_new_request_during_a_card_still_barges_in() {
    let (rpc, mut seen, cards) = card_up().await;
    let request = "actually open my email and read the newest one first";
    let lines = say(&rpc, &cards, request).await;
    assert_eq!(lines[0], json!({"heard": request}));
    a_turn_began(&mut seen).await;
}

/// Typed words are the owner's, never echo and never held (A7 I1). Butler
/// cuts the paused stream off before it sends them, so a held reply left
/// the turn orphaned until the card timed out.
#[tokio::test]
async fn typed_words_during_a_card_are_never_held() {
    let (rpc, mut seen, cards) = card_up().await;
    let lines = type_in(&rpc, &cards, "tell me more").await;
    assert_eq!(lines[0], json!({"heard": "tell me more"}));
    a_turn_began(&mut seen).await;

    let (rpc, mut seen, cards) = card_up().await;
    let lines = type_in(&rpc, &cards, "Allow it").await;
    assert_eq!(
        lines,
        [json!({"answered": {"kind": "confirmed", "yes": true}})]
    );
    assert_eq!(called(&mut seen), ["question.respond"]);
}

#[tokio::test]
async fn regents_own_allow_never_approves() {
    let (rpc, mut seen, cards) = card_up().await;
    // The card's own button word, in Regent's voice while he asks.
    for heard in ["Allow", "Allow it", "Allow it?"] {
        let lines = say(&rpc, &cards, heard).await;
        assert_eq!(lines, held("card_echo"), "{heard}");
    }
    assert!(called(&mut seen).is_empty(), "never question.respond");
    // The owner's own answer still lands.
    let lines = say(&rpc, &cards, "No, don't.").await;
    assert_eq!(
        lines,
        [json!({"answered": {"kind": "confirmed", "yes": false}})]
    );
    assert_eq!(called(&mut seen), ["question.respond"]);
}

#[tokio::test]
async fn a_suspected_echo_cannot_cancel_or_submit_an_agent_turn() {
    let (rpc, mut seen) = fake::deacon();
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1"));
    let _ = seen.recv().await;
    let (tx, mut rx) = mpsc::channel(8);
    run_turn(
        deps(&rpc, &Arc::default(), "here is the answer"),
        Vec::new(),
        None,
        tx,
        None,
        true,
    )
    .await;
    let msg: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
    assert_eq!(msg["heard"], "here is the answer");
    assert!(rx.recv().await.is_none());
    assert!(seen.try_recv().is_err());
}

/// "Scroll down" is done before any model hears it: the text comes back, no
/// voice, and words said right after are a new request.
#[tokio::test]
async fn a_command_is_done_without_a_turn() {
    let (rpc, mut seen) = fake::deacon();
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1"));
    let deps = deps(&rpc, &Arc::default(), "scroll down");
    let last_heard = Arc::clone(&deps.last_heard);
    let (tx, mut rx) = mpsc::channel(8);
    let turn = run_turn(deps, Vec::new(), None, tx, None, false);
    let ended = tokio::time::timeout(Duration::from_secs(5), turn).await;
    ended.expect("the words went to the model");
    let mut lines = Vec::new();
    while let Some(line) = rx.recv().await {
        lines.push(serde_json::from_str::<Value>(&line).unwrap());
    }
    assert_eq!(lines[0], json!({"heard": "scroll down"}));
    assert_eq!(lines[1], json!({"reply": "Scrolled down."}));
    assert!(lines[2].get("timing").is_some());
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(called(&mut seen), ["session.create", "turn.instant"]);
    let next = last_heard.join("s1", "what is this?", true, Instant::now());
    assert_eq!(next, "what is this?");
}
