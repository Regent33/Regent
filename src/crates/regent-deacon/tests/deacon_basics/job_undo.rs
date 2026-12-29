//! `job.diff` and `job.undo`: what a background job changed, and putting it
//! back. A running job is never undone underneath itself.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::application::job_files::JobFiles;
use regent_deacon::{Dispatcher, RpcRequest};
use regent_jobs::JobLimits;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

async fn call(
    d: &Dispatcher,
    rx: &mut UnboundedReceiver<String>,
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
async fn diff_lists_the_changes_and_undo_puts_them_back_once_the_job_stopped() {
    let dir = TempDir::new().unwrap();
    let (sm, _events) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.set_jobs_dir(dir.path().join("jobs"));
    let project = dir.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let file = project.join("a.txt");
    std::fs::write(&file, "before").unwrap();

    let jobs = sm.jobs();
    let (id, _) = jobs
        .claim("background", "edit", "x", JobLimits::default())
        .unwrap();
    jobs.start(&id, None);
    // What the worker's hook does before its first write.
    JobFiles::new(&sm.jobs_dir(), &id).capture(&file).unwrap();
    std::fs::write(&file, "after").unwrap();
    let (tx, mut rx) = unbounded_channel();
    let d = Dispatcher::new(sm, tx);

    let diff = call(&d, &mut rx, "job.diff", json!({ "id": &id })).await;
    assert_eq!(diff["result"]["changes"][0]["change"], "modified", "{diff}");
    let early = call(&d, &mut rx, "job.undo", json!({ "id": &id })).await;
    let message = early["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("still running"), "{early}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "after");

    jobs.fail(&id, 1, "stopped");
    let undone = call(&d, &mut rx, "job.undo", json!({ "id": &id })).await;
    assert_eq!(
        undone["result"]["undone"][0]["change"], "modified",
        "{undone}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "before");
}
