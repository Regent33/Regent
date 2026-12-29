//! Phase 1's exit criterion for the Gatekeeper layer, as Phase 2 left it:
//! wiring it in, even in shadow mode with consent, changes no turn. Since
//! Phase 2 the one thing that leaves during chat is the turn-setup question,
//! with the owner's words and two flags only, and it is logged.
//! Split from gatekeeper_rpc.rs (file-size rule); shares its rig.

use crate::gatekeeper_rpc::{config, fake, rig};
use crate::helpers::ScriptedProvider;
use regent_deacon::{DeaconConfig, RpcRequest};
use regent_gatekeeper::Mode;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// The same scripted conversation, with the layer in shadow (consent given)
/// and without it, gives identical transcripts and identical Tier 0/1 hashes;
/// in shadow, each turn sends one turn-setup question and logs one row.
#[tokio::test]
async fn shadow_changes_no_turn_and_sends_only_the_turn_setup_question() {
    // Spare replies: a turn's side calls (titles, review) draw from the same
    // script — and both rigs draw identically.
    let replies = || {
        (0..8)
            .map(|i| ScriptedProvider::text_reply(&format!("reply {i}")))
            .collect()
    };
    let jev = fake(200);
    let mut with = rig(config(Mode::Shadow), Some(Arc::clone(&jev)), replies());
    let mut without = rig(DeaconConfig::default(), None, replies());
    let mut runs = Vec::new();
    for r in [&mut with, &mut without] {
        let sid = r.sm.create_session().await.unwrap();
        let mut hashes = Vec::new();
        for turn in 0..2 {
            let params = json!({"session_id": sid.to_string(), "text": format!("hi {turn}")});
            r.d.handle(RpcRequest {
                jsonrpc: "2.0".into(),
                method: "prompt.submit".into(),
                params,
                id: Some(json!(turn)),
            })
            .await;
            loop {
                let line = tokio::time::timeout(Duration::from_secs(10), r.out.recv())
                    .await
                    .unwrap()
                    .unwrap();
                let v: Value = serde_json::from_str(&line).unwrap();
                if v.get("method").and_then(Value::as_str) == Some("turn.complete") {
                    hashes.push((
                        v["params"]["tier0_hash"].clone(),
                        v["params"]["tier1_hash"].clone(),
                    ));
                    break;
                }
            }
        }
        let store = regent_store::Store::open(&r.dir.path().join("state.db")).unwrap();
        let transcript: Vec<_> = store
            .get_conversation(&sid)
            .unwrap()
            .into_iter()
            .map(|row| (format!("{:?}", row.message.role), row.message.content))
            .collect();
        runs.push((hashes, transcript));
    }
    // Equal AND real: both turns answered, with hashes, in each rig.
    for (hashes, transcript) in &runs {
        assert!(
            hashes
                .iter()
                .all(|(t0, t1)| t0.is_string() && t1.is_string()),
            "{hashes:?}"
        );
        let replies: Vec<_> = transcript
            .iter()
            .filter(|(role, _)| role == "Assistant")
            .collect();
        assert_eq!(replies.len(), 2, "{transcript:?}");
        assert!(
            replies
                .iter()
                .all(|(_, c)| c.as_deref().is_some_and(|c| c.starts_with("reply"))),
            "{transcript:?}"
        );
    }
    assert_eq!(runs[0], runs[1], "shadow must not change a turn");
    // Spawned beside the turn: give the two questions and their rows a moment.
    let store = regent_store::Store::open(&with.dir.path().join("state.db")).unwrap();
    let mut rows = Vec::new();
    for _ in 0..50 {
        rows = store.gatekeeper_decisions(10).unwrap();
        if jev.calls.load(Ordering::SeqCst) == 2 && rows.len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    assert_eq!(jev.calls.load(Ordering::SeqCst), 2, "one question per turn");
    for (turn, body) in jev.bodies.lock().unwrap().iter().enumerate() {
        let fields: Vec<&String> = body["state"].as_object().unwrap().keys().collect();
        assert_eq!(
            fields,
            ["editor_open", "has_attachment", "user_message"],
            "{body}"
        );
        assert_eq!(body["state"]["user_message"], format!("hi {turn}"));
    }
    assert_eq!(rows.len(), 2);
    for row in &rows {
        assert_eq!(
            (row.kind.as_str(), row.mode.as_str()),
            ("turn_setup", "shadow")
        );
        assert!(row.session_id.is_some(), "tied to its session");
        assert_eq!(row.action.as_deref(), Some("none"), "{row:?}");
        assert!(row.fallback_reason.is_none(), "{row:?}");
    }
    // Step 2.4: each row gets labelled with what its turn did ("hi" used no
    // tools, and the fake predicted none: correct).
    // Up to 10 s: the label is written by a background task, and under a full
    // parallel test run 4 s was not always enough.
    let mut labels = Vec::new();
    for _ in 0..250 {
        labels = store.gatekeeper_decisions(10).unwrap();
        if labels.iter().all(|r| r.label.is_some()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    for row in &labels {
        let label: Value = serde_json::from_str(row.label.as_deref().unwrap()).unwrap();
        assert_eq!(label["verdict"], "correct", "{label}");
        assert_eq!(row.label_source.as_deref(), Some("auto:turn"));
    }
}
