//! A deacon for tests elsewhere in the crate: it starts `s1`, `s2`, ...,
//! resolves every card answer, acts on "scroll down" with no model, and
//! reports each method it sees.
use super::DeaconRpc;
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

pub(crate) fn deacon() -> (Arc<DeaconRpc>, mpsc::UnboundedReceiver<String>) {
    let (client_io, server_io) = tokio::io::duplex(4096);
    let (cr, cw) = tokio::io::split(client_io);
    let (sr, mut sw) = tokio::io::split(server_io);
    let rpc = DeaconRpc::from_io(cr, cw);
    let (seen_tx, seen_rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(sr).lines();
        let mut made = 0;
        while let Ok(Some(line)) = lines.next_line().await {
            let msg: Value = serde_json::from_str(&line).unwrap();
            let method = msg["method"].as_str().unwrap_or_default().to_owned();
            let result = match method.as_str() {
                "session.create" => {
                    made += 1;
                    json!({"session_id": format!("s{made}")})
                }
                // One of its own session, one of a chat in the App.
                "job.list" => {
                    let job = |from: &str, label: &str| {
                        json!({
                            "id": label, "label": label, "state": "running", "step": 3,
                            "last_activity": "blender__look", "parent_session_id": from,
                            "asks": {"questionnaire": {"id": "approve-1"}},
                        })
                    };
                    json!([job("s1", "The tower"), job("sess_app", "Another")])
                }
                "attachment.put" => json!({"path": "/kept"}),
                "question.respond" => json!({"resolved": true}),
                "turn.instant" if msg["params"]["text"] == "scroll down" => {
                    json!({"done": "Scrolled down."})
                }
                "model.set" => json!({"model": msg["params"]["model"]}),
                "turn.ahead" => json!({"done": msg["params"]["text"] == "test", "again": false}),
                // Its look at their screen isn't over yet.
                "turn.head_start" if msg["params"]["text"] == "Look there." => {
                    json!({"asked": false})
                }
                // The model's answer to anything else is one sentence.
                "turn.head_start" => {
                    let id = msg["params"]["id"].clone();
                    let words = json!({"id": id, "text": "Early answer."});
                    let words = json!({"method": "turn.words", "params": words});
                    sw.write_all(format!("{words}\n").as_bytes()).await.ok();
                    json!({"asked": true})
                }
                _ => json!({}),
            };
            seen_tx.send(method).ok();
            let reply = json!({"jsonrpc": "2.0", "id": msg["id"], "result": result});
            if sw.write_all(format!("{reply}\n").as_bytes()).await.is_err() {
                break;
            }
        }
    });
    (rpc, seen_rx)
}
