//! Regent's agent at work for a live model.
use super::*;
use crate::infra::http::tests::app;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::{UnboundedReceiver, channel};

/// An engine whose turn writes `reply` and ends, or never ends without one.
fn engine(reply: Option<&'static str>) -> (Arc<DeaconRpc>, UnboundedReceiver<Value>) {
    let (client_io, server_io) = tokio::io::duplex(8192);
    let (cr, cw) = tokio::io::split(client_io);
    let (sr, mut sw) = tokio::io::split(server_io);
    let (seen_tx, seen_rx) = unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(sr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let msg: Value = serde_json::from_str(&line).unwrap();
            let mut out = vec![json!({"id": msg["id"], "result": {"session_id": "s1"}})];
            if msg["method"] == "prompt.submit" {
                let words = |method: &str, text: &str| json!({"method": method, "params": {"session_id": "s1", "text": text}});
                out = match reply {
                    Some(reply) => vec![words("message.delta", reply), words("turn.complete", "")],
                    None => vec![],
                };
            }
            seen_tx.send(msg).ok();
            for line in out {
                sw.write_all(format!("{line}\n").as_bytes()).await.ok();
            }
        }
    });
    (DeaconRpc::from_io(cr, cw), seen_rx)
}

fn caller(tx: Sender<String>) -> Caller {
    Caller {
        state: app().1,
        session: "s1".into(),
        words: async { None }.boxed().shared(),
        tx,
        note: None,
        answer: Arc::default(),
    }
}

#[tokio::test]
async fn its_diagram_goes_on_the_page_and_only_its_words_are_said() {
    let reply = "```json\n{\"type\":\"flow\",\"title\":\"Seed\"}\n```\nIt drinks, then it sprouts.";
    let (agent, _seen) = engine(Some(reply));
    agent.begin_session().await.unwrap();
    let (tx, mut rx) = channel(16);
    let said = caller(tx).work(&agent, "How does a seed grow?").await;
    assert_eq!(said.trim(), "It drinks, then it sprouts.");
    let mut lines = Vec::new();
    while let Some(line) = rx.recv().await {
        lines.push(line);
    }
    let drawn = lines.iter().filter(|l| l.contains("\"drawn\"")).count();
    assert_eq!(drawn, 1, "{lines:?}");
}

/// "Stop!" ends what the agent was doing, not only the voice.
#[tokio::test]
async fn work_that_is_cut_off_stops() {
    let (agent, mut seen) = engine(None);
    agent.begin_session().await.unwrap();
    let (tx, _rx) = channel(16);
    let work = caller(tx);
    let wait = Duration::from_millis(200);
    let cut_off = tokio::time::timeout(wait, work.work(&agent, "Send it.")).await;
    assert!(cut_off.is_err());
    let mut methods = Vec::new();
    while let Ok(Some(msg)) = tokio::time::timeout(wait, seen.recv()).await {
        methods.push(msg["method"].as_str().unwrap().to_owned());
    }
    let sent = methods.iter().position(|m| m == "prompt.submit").unwrap();
    assert!(
        methods[sent..].contains(&"turn.interrupt".to_owned()),
        "{methods:?}"
    );
}

#[test]
fn a_long_answer_ends_with_a_whole_sentence() {
    assert_eq!(cut("Short."), "Short.");
    let long = "Ein Satz über Käse. ".repeat(200);
    let part = cut(&long);
    assert!(part.len() < MOST_SAID + 40);
    assert!(part.ends_with("Käse. (There is more: offer it.)"), "{part}");
}
