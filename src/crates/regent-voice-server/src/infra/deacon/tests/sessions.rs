//! Sessions per caller: the App and a call page together, 2026-10-19.
use super::*;

/// A deacon that hands out `s1`, `s2`, ... and reports every method it sees.
fn fake() -> (Arc<DeaconRpc>, mpsc::UnboundedReceiver<String>) {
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
            let id = msg.get("id").cloned().unwrap_or(Value::Null);
            let method = msg["method"].as_str().unwrap().to_owned();
            let result = if method == "session.create" {
                made += 1;
                json!({"session_id": format!("s{made}")})
            } else {
                json!({})
            };
            seen_tx.send(method).unwrap();
            let reply = json!({"jsonrpc": "2.0", "id": id, "result": result});
            sw.write_all(format!("{reply}\n").as_bytes()).await.unwrap();
        }
    });
    (rpc, seen_rx)
}

#[tokio::test]
async fn a_second_caller_gets_its_own_session_and_interrupts_no_one() {
    let (rpc, mut seen) = fake();
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1")); // Butler
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s2")); // the CLI's call page
    let mut methods = Vec::new();
    while let Ok(m) = seen.try_recv() {
        methods.push(m);
    }
    assert_eq!(
        methods,
        ["session.create", "session.create"],
        "no turn.interrupt"
    );
}

#[tokio::test]
async fn a_caller_reaches_only_a_session_this_server_started() {
    let (rpc, _seen) = fake();
    rpc.begin_session().await;
    rpc.begin_session().await;
    assert_eq!(rpc.caller_session(Some("s1")).await.as_deref(), Some("s1"));
    assert_eq!(rpc.caller_session(Some("sess_owner_chat")).await, None);
    // Naming none gets the fallback session: a third, never Butler's.
    assert_eq!(rpc.caller_session(None).await.as_deref(), Some("s3"));
}

#[tokio::test]
async fn a_waiting_approval_does_not_block_the_other_voice_window() {
    let (client, server) = tokio::io::duplex(8192);
    let (cr, cw) = tokio::io::split(client);
    let (sr, mut sw) = tokio::io::split(server);
    let rpc = DeaconRpc::from_io(cr, cw);
    rpc.own.lock().await.extend(["a".into(), "b".into()]);
    let (started, mut waiting) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(sr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let req: Value = serde_json::from_str(&line).unwrap();
            let id = &req["id"];
            if req["method"] == "turn.interrupt" {
                let reply = json!({"id":id,"result":{"cancelled":false}});
                sw.write_all(format!("{reply}\n").as_bytes()).await.unwrap();
            } else if req["params"]["session_id"] == "a" {
                started.send(()).unwrap();
            } else {
                for event in [
                    json!({"method":"message.delta","params":{"session_id":"b","text":"second"}}),
                    json!({"method":"turn.complete","params":{"session_id":"b"}}),
                    json!({"method":"message.delta","params":{"session_id":"a","text":"first"}}),
                    json!({"method":"turn.complete","params":{"session_id":"a"}}),
                ] {
                    sw.write_all(format!("{event}\n").as_bytes()).await.unwrap();
                }
            }
        }
    });
    let (a, mut first) = mpsc::unbounded_channel();
    let (b, mut second) = mpsc::unbounded_channel();
    let both = async {
        tokio::join!(
            rpc.stream_turn_with_questions(Some("a"), "one", a, None),
            async {
                waiting.recv().await.unwrap();
                rpc.stream_turn_with_questions(Some("b"), "two", b, None)
                    .await;
            }
        );
    };
    tokio::time::timeout(Duration::from_secs(2), both)
        .await
        .unwrap();
    assert_eq!(first.recv().await.as_deref(), Some("first"));
    assert_eq!(second.recv().await.as_deref(), Some("second"));
}
