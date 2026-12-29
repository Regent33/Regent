//! `job.get` — one job by the id a person or the model has in hand, often
//! shortened (the 2026-11-19 reply quoted `job-0f37…`). And `job.list {all}`,
//! which keeps a delivered job findable instead of letting it vanish.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use regent_jobs::{JobLimits, JobOrigin};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

async fn call(
    d: &Dispatcher,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
    method: &str,
    params: Value,
) -> Value {
    d.handle(RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params,
        id: Some(json!(1)),
    })
    .await;
    serde_json::from_str(&rx.recv().await.unwrap()).unwrap()
}

#[tokio::test]
async fn job_get_resolves_a_unique_prefix_and_refuses_an_ambiguous_one() {
    let dir = TempDir::new().unwrap();
    let (sm, _events) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let jobs = sm.jobs();
    let origin = JobOrigin {
        parent_session: Some("sess-chat".into()),
        workspace: Some("D:/quiz".into()),
        ..Default::default()
    };
    // Same label twice shares the label hash, so that hash alone is ambiguous.
    let (first, _) = jobs
        .claim_from("background", "build", "x", JobLimits::default(), &origin)
        .unwrap();
    jobs.start(&first, None);
    jobs.attach_session(&first, "sess-worker");
    jobs.fail(&first, 1, "boom");
    jobs.claim("background", "build", "x", JobLimits::default())
        .unwrap();
    let (other, _) = jobs
        .claim("background", "deck", "x", JobLimits::default())
        .unwrap();
    let (tx, mut rx) = unbounded_channel();
    let d = Dispatcher::new(sm, tx);

    let unique = call(&d, &mut rx, "job.get", json!({ "id": &other[..12] })).await;
    assert_eq!(unique["result"]["id"], other.as_str(), "{unique}");

    let full = call(&d, &mut rx, "job.get", json!({ "id": &first })).await;
    let row = &full["result"];
    assert_eq!(row["session_id"], "sess-worker", "{row}");
    assert_eq!(row["parent_session_id"], "sess-chat", "{row}");
    assert_eq!(row["workspace"], "D:/quiz", "{row}");
    assert!(row["artifacts"].is_array(), "{row}");

    let ambiguous = call(&d, &mut rx, "job.get", json!({ "id": &first[..20] })).await;
    let message = ambiguous["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("more than one"), "{ambiguous}");

    // Delivered, so the default listing drops it; `all` keeps it findable.
    jobs.mark_delivered(std::slice::from_ref(&first));
    let live = call(&d, &mut rx, "job.list", json!({})).await;
    assert!(!live.to_string().contains(&first), "{live}");
    let all = call(&d, &mut rx, "job.list", json!({ "all": true })).await;
    assert!(all.to_string().contains(&first), "{all}");
}
