use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// An engine that keeps a file unless it is called "bad", and ends each turn at
/// once. Reports every request.
fn engine() -> (Arc<DeaconRpc>, mpsc::UnboundedReceiver<Value>) {
    let (client_io, server_io) = tokio::io::duplex(4096);
    let (cr, cw) = tokio::io::split(client_io);
    let (sr, mut sw) = tokio::io::split(server_io);
    let (seen_tx, seen_rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(sr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let msg: Value = serde_json::from_str(&line).unwrap();
            let name = msg["params"]["name"].as_str().unwrap_or_default();
            let mut reply = json!({"jsonrpc": "2.0", "id": msg["id"], "result": {}});
            match msg["method"].as_str().unwrap() {
                "session.create" => reply["result"] = json!({"session_id": "s1"}),
                "attachment.put" if name == "bad" => {
                    reply["error"] = json!({"code": -32602, "message": "too big"});
                }
                "attachment.put" => reply["result"] = json!({"path": format!("/kept/{name}")}),
                "prompt.submit" => {
                    reply = json!({"method": "message.complete",
                        "params": {"session_id": "s1", "text": "It is a cat."}});
                }
                _ => {}
            }
            seen_tx.send(msg).ok();
            sw.write_all(format!("{reply}\n").as_bytes()).await.ok();
        }
    });
    (DeaconRpc::from_io(cr, cw), seen_rx)
}

async fn submitted(rpc: &Arc<DeaconRpc>, seen: &mut mpsc::UnboundedReceiver<Value>) -> Value {
    let (dtx, _drx) = mpsc::unbounded_channel();
    let asked = Arc::clone(rpc);
    let turn = tokio::spawn(async move { asked.stream_turn("what is this?", dtx).await });
    loop {
        let msg = seen.recv().await.unwrap();
        if msg["method"] == "prompt.submit" {
            turn.abort();
            return msg["params"].clone();
        }
    }
}

#[tokio::test]
async fn the_next_request_takes_the_files_along_once() {
    let (rpc, mut seen) = engine();
    let sid = rpc.ensure_session().await.unwrap();
    rpc.hand_file(&sid, "cat.png", b"abc").await.unwrap();
    rpc.hand_file(&sid, "dog.png", b"abc").await.unwrap();
    rpc.take_file_back(&sid, "dog.png");
    assert!(rpc.has_files(&sid) && !rpc.has_files("another"));
    assert_eq!(rpc.new_files(&sid), ["cat.png"], "a live model hears of it");
    assert!(rpc.new_files(&sid).is_empty(), "once");
    let params = submitted(&rpc, &mut seen).await;
    assert_eq!(params["attachments"], json!(["/kept/cat.png"]));
    let params = submitted(&rpc, &mut seen).await;
    assert_eq!(params.get("attachments"), None, "only once");
}

#[tokio::test]
async fn a_refused_file_says_why_and_does_not_wait() {
    let (rpc, _seen) = engine();
    let sid = rpc.ensure_session().await.unwrap();
    let refused = rpc.hand_file(&sid, "bad", b"abc").await;
    assert_eq!(refused, Err("too big".to_owned()));
    assert!(!rpc.has_files(&sid));
}

#[test]
fn a_file_is_called_what_its_owner_called_it() {
    let id = "0b0f3a52-7c11-4c0e-9d53-0c9f6a1f2b3c";
    assert_eq!(given_name(&format!("{id}-my cat.png")), "my cat.png");
    assert_eq!(given_name(&format!("pasted-{id}-image.png")), "image.png");
    assert_eq!(given_name("cat.png"), "cat.png");
    assert_eq!(given_name("a\nb.txt"), "ab.txt");
}
