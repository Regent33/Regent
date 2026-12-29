//! A background worker pauses between two steps for as long as it is asked to,
//! and goes on, or ends, from there.

use crate::helpers::ScriptedProvider;
use crate::worker_rig::{a_step, working};
use serde_json::json;
use std::time::Duration;

/// The 45-minute limit doesn't run while it waits, and it still counts as
/// alive for another deacon starting up.
#[tokio::test]
async fn a_paused_worker_waits_as_long_as_it_takes_and_goes_on() {
    let done = ScriptedProvider::text_reply("done");
    let mut rig = working(vec![a_step(), done]).await;
    let id = json!({ "id": rig.job });
    let asked = rig.rpc("job.pause", id.clone()).await;
    assert_eq!(asked["result"]["requested"], true, "{asked}");
    let row = rig.rpc("job.get", id.clone()).await;
    assert_eq!(row["result"]["pause_requested"], true, "{row}");
    assert_eq!(row["result"]["paused"], false, "still on its step: {row}");
    rig.go(2);
    rig.event("job.paused").await;

    let since = std::time::Instant::now();
    tokio::time::pause();
    tokio::time::sleep(Duration::from_secs(2 * 60 * 60)).await;
    tokio::time::resume();
    // Another deacon starts. A lease of half the wait: only a worker that
    // kept its heartbeat while paused is still within it.
    let jobs = rig.sm.jobs();
    jobs.recover_abandoned(since.elapsed().as_secs_f64() / 2.0);
    let row = rig.rpc("job.get", id.clone()).await;
    assert_eq!(row["result"]["state"], "running", "{row}");
    assert_eq!(row["result"]["paused"], true, "{row}");
    assert_eq!(
        rig.model.seen.lock().unwrap().len(),
        1,
        "no step while paused"
    );
    let (note, _) = rig.sm.jobs().pending_updates();
    assert!(note.contains("PAUSED"), "{note}");

    rig.rpc("job.resume", id).await;
    rig.event("job.resumed").await;
    assert_eq!(
        rig.event("job.finished").await["params"]["state"],
        "finished"
    );
}

#[tokio::test]
async fn a_paused_worker_can_be_stopped() {
    let mut rig = working(vec![a_step()]).await;
    rig.rpc("job.pause", json!({ "id": rig.job })).await;
    rig.go(1);
    rig.event("job.paused").await;
    rig.rpc("job.cancel", json!({ "id": rig.job })).await;
    tokio::time::pause();
    let end = rig.event("job.finished").await;
    assert_eq!(end["params"]["state"], "cancelled", "{end}");
    let row = rig.rpc("job.get", json!({ "id": rig.job })).await;
    assert_eq!(row["result"]["paused"], false, "{row}");
}
