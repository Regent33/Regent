//! Phase 2, step 2.5: the evidence read back over RPC. A shadow turn's row
//! shows in `gatekeeper.ledger` and `gatekeeper.why` without the words that
//! were sent; the owner's hand label replaces the automatic one; the report
//! counts it. Shares gatekeeper_rpc.rs's rig.

use crate::gatekeeper_rpc::{call, config, fake, rig};
use crate::helpers::ScriptedProvider;
use regent_gatekeeper::Mode;
use serde_json::{Value, json};
use std::time::Duration;

#[tokio::test]
async fn a_shadow_turn_is_read_back_labelled_and_reported() {
    let replies = (0..6)
        .map(|i| ScriptedProvider::text_reply(&format!("reply {i}")))
        .collect();
    let mut r = rig(config(Mode::Shadow), Some(fake(200)), replies);
    let sid = r.sm.create_session().await.unwrap().to_string();
    let submit = json!({"session_id": sid, "text": "what time is it"});
    call(&mut r, "prompt.submit", submit).await;

    // The row (and its automatic label) land beside the turn.
    let mut rows = Value::Null;
    for _ in 0..100 {
        rows = call(&mut r, "gatekeeper.ledger", json!({"kind": "turn_setup"})).await;
        let first = &rows["result"]["decisions"][0];
        if first["label"].is_object() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    let row = &rows["result"]["decisions"][0];
    assert_eq!(row["session_id"], sid.as_str());
    assert_eq!(
        row["fields"],
        json!(["user_message", "has_attachment", "editor_open"])
    );
    assert!(
        !row.to_string().contains("what time is it"),
        "never the words: {row}"
    );
    assert_eq!(row["label_source"], "auto:turn", "{row}");

    let why = call(&mut r, "gatekeeper.why", json!({"session_id": sid})).await;
    assert_eq!(why["result"]["decision"]["id"], row["id"]);

    let id = row["id"].as_i64().unwrap();
    let bad = call(
        &mut r,
        "gatekeeper.label",
        json!({"id": id, "verdict": "maybe"}),
    )
    .await;
    assert!(bad["error"].is_object(), "{bad}");
    let labelled = call(
        &mut r,
        "gatekeeper.label",
        json!({"id": id, "verdict": "wrong"}),
    )
    .await;
    assert_eq!(labelled["result"]["labelled"], true);
    let after = call(&mut r, "gatekeeper.why", json!({"session_id": sid})).await;
    assert_eq!(after["result"]["decision"]["label_source"], "user");

    let report = call(&mut r, "gatekeeper.report", json!({})).await;
    let report = &report["result"];
    assert_eq!(report["kind"], "turn_setup");
    assert_eq!(report["decisions"], 1);
    assert_eq!(report["labelled"], 1);
    assert_eq!(report["accuracy"]["all"], 0.0, "the owner said wrong");
    assert_eq!(report["enough_to_judge"], false);
}
