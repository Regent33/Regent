//! The worker's tool calls are what the ledger knows about a running job: its
//! step count, its last activity, and the files it wrote.

use super::JobHook;
use regent_jobs::{JobLedger, JobLimits};
use regent_store::Store;
use regent_tools::DispatchHook;
use serde_json::json;
use std::sync::{Arc, OnceLock};

fn rig() -> (
    JobHook,
    Arc<JobLedger>,
    String,
    tokio::sync::mpsc::UnboundedReceiver<String>,
    tempfile::TempDir,
) {
    let jobs = Arc::new(JobLedger::new(Arc::new(Store::open_in_memory().unwrap())));
    let (id, _) = jobs
        .claim("background", "build", "x", JobLimits::default())
        .unwrap();
    jobs.attach_session(&id, "sess-worker");
    let session = Arc::new(OnceLock::new());
    session.set("sess-worker".to_owned()).unwrap();
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let jobs_dir = root.path().join("jobs");
    let hook = JobHook::new(session, Arc::clone(&jobs), project, jobs_dir, tx);
    (hook, jobs, id, rx, root)
}

/// T5.2: the first write to a file inside the folder keeps its bytes for
/// undo; a path outside the folder is never copied into Regent's home.
#[tokio::test]
async fn the_first_write_keeps_a_pre_image_inside_the_folder_only() {
    let (hook, _jobs, id, _rx, root) = rig();
    let file = root.path().join("project").join("a.txt");
    std::fs::write(&file, "before").unwrap();
    let outside = root.path().join("secret.txt");
    std::fs::write(&outside, "keep out").unwrap();

    hook.before_dispatch("write_file", &json!({"path": "a.txt", "content": "after"}));
    std::fs::write(&file, "after").unwrap();
    hook.after_dispatch("write_file", "ok");
    hook.before_dispatch(
        "write_file",
        &json!({"path": outside.display().to_string()}),
    );
    hook.after_dispatch("write_file", r#"{"error":"outside"}"#);

    // One a command deletes by its name comes back too (blind test, 2026-12-30).
    let notes = root
        .path()
        .join("project")
        .join("docs")
        .join("my notes.txt");
    std::fs::create_dir_all(notes.parent().unwrap()).unwrap();
    std::fs::write(&notes, "a year of them").unwrap();
    let del = r#"cd docs && del /q "my notes.txt" nothing.txt"#;
    hook.before_dispatch("terminal", &json!({ "command": del }));
    std::fs::remove_file(&notes).unwrap();

    let files = crate::application::job_files::JobFiles::new(&root.path().join("jobs"), &id);
    let mut changes = files.diff();
    changes.sort_by_key(|c| c.change);
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes.remove(0).change, "deleted");
    assert_eq!(changes[0].change, "modified");
    files.undo().unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "before");
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "a year of them");
}

#[tokio::test]
async fn a_tool_call_bumps_the_step_and_a_write_records_an_artifact() {
    let (hook, jobs, id, mut rx, root) = rig();
    let args = json!({"path": "src/play.tsx", "content": "x"});
    hook.before_dispatch("write_file", &args);
    hook.after_dispatch("write_file", r#"{"ok":true}"#);

    let job = jobs.find(&id).unwrap();
    assert_eq!(job.step, 1);
    assert_eq!(
        job.last_activity.as_deref(),
        Some("write_file src/play.tsx")
    );
    let expected = root
        .path()
        .join("project")
        .join("src/play.tsx")
        .display()
        .to_string();
    assert_eq!(jobs.artifacts(&id), vec![expected], "the write is evidence");

    let line = rx.try_recv().expect("job.progress is announced");
    let event: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(event["method"], "job.progress");
    assert_eq!(event["params"]["job_id"], id.as_str());
    assert_eq!(event["params"]["step"], 1);
}

#[tokio::test]
async fn a_refused_write_is_not_an_artifact() {
    let (hook, jobs, id, _rx, _root) = rig();
    let args = json!({"path": "C:/elsewhere/x.txt", "content": "x"});
    hook.before_dispatch("write_file", &args);
    hook.after_dispatch(
        "write_file",
        r#"{"error":"outside this session's workspace"}"#,
    );
    assert!(jobs.artifacts(&id).is_empty());
}

#[tokio::test]
async fn a_patch_records_the_files_it_adds_and_updates() {
    let (hook, jobs, id, _rx, root) = rig();
    let patch = "*** Begin Patch\n*** Add File: a.txt\n+hi\n*** Update File: b.txt\n@@\n-x\n+y\n*** End Patch";
    hook.before_dispatch("apply_patch", &json!({ "patch": patch }));
    hook.after_dispatch("apply_patch", "applied");
    let got = jobs.artifacts(&id);
    assert_eq!(got.len(), 2, "{got:?}");
    let project = root.path().join("project").display().to_string();
    assert!(got[0].ends_with("a.txt") && got[0].starts_with(&project));
}
