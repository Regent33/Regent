//! A memory that waits, asked about on a call: from the end of the answer to
//! what the engine is told.
use super::*;
use crate::domain::spoken_answer::{Heard, PendingCards};
use crate::infra::deacon::DeaconRpc;
use crate::infra::engines::{AsrEngine, TtsEngine};
use regent_kernel::AudioBuffer;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

struct Hears(&'static str);
impl AsrEngine for Hears {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok(self.0.to_owned())
    }
}

/// A voice that takes no time.
struct Quick;
impl TtsEngine for Quick {
    fn synthesize(&self, _: &str) -> Result<AudioBuffer, String> {
        Ok(AudioBuffer {
            samples: vec![0; 16],
            sample_rate: 16_000,
            channels: 1,
        })
    }
}

/// An engine whose answer is over and left `content` waiting. `saves`: whether
/// approving works. Every method it was asked for comes out, with its id.
async fn engine(
    content: &'static str,
    saves: bool,
) -> (Arc<DeaconRpc>, mpsc::UnboundedReceiver<(String, Value)>) {
    let (client, server) = tokio::io::duplex(8192);
    let (cr, cw) = tokio::io::split(client);
    let (sr, mut sw) = tokio::io::split(server);
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(sr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).unwrap();
            let method = asked["method"].as_str().unwrap_or_default().to_owned();
            let row = |id: &str, session: &str, at: f64, content: &str| json!({"id": id, "session_id": session, "created_at": at, "content": content});
            let result = match method.as_str() {
                "session.create" => json!({"session_id": "s1"}),
                "memory.pending" => json!([
                    row("pw_old", "s1", 1.0, "Something from before"),
                    row("pw_1", "s1", 2.0, content),
                    row("pw_other", "s2", 3.0, "Another chat's"),
                ]),
                "memory.approve" => json!({"approved": true}),
                _ => json!({}),
            };
            let reply = match method == "memory.approve" && !saves {
                true => json!({"id": asked["id"], "error": {"code": -32000, "message": "full"}}),
                false => json!({"id": asked["id"], "result": result}),
            };
            let mut out = vec![reply];
            if method == "prompt.submit" {
                let sid = json!("s1");
                out.push(json!({"method": "memory.waiting", "params": {"session_id": sid}}));
                out.push(json!({"method": "message.delta", "params": {"session_id": sid, "text": "Yes, the 6:10 suits you."}}));
                out.push(json!({"method": "turn.complete", "params": {"session_id": sid}}));
            }
            tx.send((method, asked["params"]["id"].clone())).ok();
            for line in out {
                sw.write_all(format!("{line}\n").as_bytes()).await.ok();
            }
        }
    });
    let rpc = DeaconRpc::from_io(cr, cw);
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1"));
    (rpc, rx)
}

fn deps(rpc: &Arc<DeaconRpc>, cards: &Arc<PendingCards>, heard: &'static str) -> TurnDeps {
    TurnDeps {
        engines: Engines {
            asr: Some(Arc::new(Hears(heard))),
            tts: Some(Arc::new(Quick)),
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

/// Says `heard` into the call; everything that comes back.
async fn say(rpc: &Arc<DeaconRpc>, cards: &Arc<PendingCards>, heard: &'static str) -> Vec<Value> {
    let (tx, mut rx) = mpsc::channel(256);
    tokio::spawn(run_turn(
        deps(rpc, cards, heard),
        Vec::new(),
        None,
        tx,
        None,
        false,
    ));
    let mut lines = Vec::new();
    while let Some(line) = rx.recv().await {
        lines.push(serde_json::from_str::<Value>(&line).unwrap());
    }
    lines
}

fn told(seen: &mut mpsc::UnboundedReceiver<(String, Value)>, method: &str) -> Vec<Value> {
    std::iter::from_fn(|| seen.try_recv().ok())
        .filter(|(name, _)| name == method)
        .map(|(_, id)| id)
        .collect()
}

const EARLY: &str = "Always takes the earliest train";

#[tokio::test]
async fn he_asks_after_his_answer_and_a_yes_saves_exactly_that() {
    let (rpc, mut seen) = engine(EARLY, true).await;
    let cards = Arc::new(PendingCards::default());
    let lines = say(&rpc, &cards, "Which train suits me?").await;
    let place = |found: &dyn Fn(&Value) -> bool| lines.iter().position(found).unwrap();
    let answered = place(&|l| l["say"] == "Yes, the 6:10 suits you.");
    let shown = place(&|l| l["keep"] == json!({"id": "pw_1", "content": EARLY}));
    let asked = place(&|l| l["filler"] == format!("Should I remember this? {EARLY}"));
    assert!(answered < shown && shown < asked, "{lines:?}");

    // He said "yes" himself a moment ago; once that was heard, it is theirs.
    tokio::time::sleep(Duration::from_millis(20)).await;
    let lines = say(&rpc, &cards, "Yes, please.").await;
    assert_eq!(told(&mut seen, "memory.approve"), [json!("pw_1")]);
    assert!(lines.contains(&json!({"keep": null})), "{lines:?}");
    assert!(lines.contains(&json!({"reply": "Okay, I'll remember that."})));
    assert!(
        lines
            .iter()
            .any(|l| l["say"] == "Okay, I'll remember that.")
    );
}

#[tokio::test]
async fn a_no_drops_it_and_anything_else_is_a_new_request() {
    let (rpc, mut seen) = engine(EARLY, true).await;
    let cards = Arc::new(PendingCards::default());
    say(&rpc, &cards, "Which train suits me?").await;
    say(&rpc, &cards, "Do it again.").await; // asks once more, after that answer
    assert_eq!(told(&mut seen, "prompt.submit").len(), 2);
    tokio::time::sleep(Duration::from_millis(20)).await;
    say(&rpc, &cards, "No thanks.").await;
    assert_eq!(told(&mut seen, "memory.reject"), [json!("pw_1")]);
}

#[tokio::test]
async fn a_save_that_fails_is_said() {
    let (rpc, _seen) = engine(EARLY, false).await;
    let cards = Arc::new(PendingCards::default());
    say(&rpc, &cards, "Which train suits me?").await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    let lines = say(&rpc, &cards, "Yes").await;
    let said = lines.iter().find_map(|l| l["reply"].as_str()).unwrap();
    assert!(said.starts_with("That didn't work."), "{said}");
}

/// A "yes" would be to words nobody heard.
#[tokio::test]
async fn a_long_one_is_for_the_screen_only() {
    let long: &'static str = Box::leak(EARLY.repeat(12).into_boxed_str());
    let (rpc, mut seen) = engine(long, true).await;
    let cards = Arc::new(PendingCards::default());
    let lines = say(&rpc, &cards, "Which train suits me?").await;
    assert!(lines.iter().any(|l| l["filler"] == LONG), "{lines:?}");
    assert!(lines.iter().any(|l| l["keep"]["content"] == long));
    say(&rpc, &cards, "Yes").await;
    assert!(told(&mut seen, "memory.approve").is_empty());
}

#[test]
fn only_a_yes_or_no_and_nothing_else_answers_it() {
    let card = json!({"id": "pw_1", "questions": [
        {"id": KEEP, "kind": "confirm", "prompt": "Should I remember this? Eats no meat"}]});
    let judge = |heard: &str, quiet: Instant| {
        let cards = PendingCards::default();
        cards.put_free("s1", &card, "Yes, that place is good.", quiet);
        cards.answer("s1", heard)
    };
    let (over, playing) = (Instant::now(), Instant::now() + Duration::from_secs(9));
    let yes = |heard: Heard| match heard {
        Heard::Answer(answer) => answer["answers"][0][1]["yes"].as_bool(),
        _ => None,
    };
    for said in [
        "Yes.",
        "yeah, remember it",
        "Of course",
        "Okay",
        "do it please",
    ] {
        assert_eq!(yes(judge(said, over)), Some(true), "{said}");
    }
    for said in ["Nope", "don't", "not now, thanks"] {
        assert_eq!(yes(judge(said, over)), Some(false), "{said}");
    }
    for said in [
        "Do it again",
        "Stop",
        "No idea, what time is it",
        "And tomorrow?",
    ] {
        assert_eq!(judge(said, over), Heard::NewTurn, "{said}");
    }
    // Still being heard saying "Yes, that place…": this may be his own voice.
    assert_eq!(judge("Yes", playing), Heard::Waits);
}
