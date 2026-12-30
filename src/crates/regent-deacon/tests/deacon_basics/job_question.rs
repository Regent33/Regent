//! A question from a background job: no open chat shows it, so it stands in the
//! list of jobs. It ran out unseen, and counted as a no (owner, 2026-12-29).

use crate::helpers::ScriptedProvider;
use crate::worker_rig::{rig, tool};
use serde_json::{Value, json};

#[tokio::test]
async fn it_is_in_the_list_until_it_is_answered() {
    let job = json!({ "task": "tidy the board", "label": "tidy" });
    let clear = tool("kanban", &json!({ "action": "remove", "all": true }));
    let done = ScriptedProvider::text_reply("the board is as it was");
    let mut rig = rig(tool("background_task", &job), vec![clear, done], false).await;
    rig.sm.kanban_create("Buy milk", "", None, true).unwrap();
    let row = |list: Value| list["result"][0].clone();
    assert!(row(rig.rpc("job.list", json!({})).await)["asks"].is_null());
    rig.go(2);
    let asked = rig.event("approval.request").await["params"].clone();
    let job = row(rig.rpc("job.list", json!({})).await);
    assert_eq!(job["asks"], asked, "{job}");
    assert_eq!(job["asks"]["session_id"], job["session_id"]);
    let answer = json!({
        "session_id": job["session_id"], "approved": false, "feedback": "keep them"
    });
    rig.rpc("approval.respond", answer).await;
    rig.event("job.finished").await;
    let list = rig.rpc("job.list", json!({})).await;
    assert!(row(list)["asks"].is_null(), "answered");
    let cards = rig.sm.kanban_list(None).unwrap();
    assert!(cards.iter().any(|card| card.title == "Buy milk"));
}
