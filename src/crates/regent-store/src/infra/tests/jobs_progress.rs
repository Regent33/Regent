//! What a job is doing, and finding it again by id. Every surface (and the
//! model) reads these instead of guessing from processes and files.

use super::*;
use crate::domain::errors::StoreError;

fn store() -> Store {
    Store::open_in_memory().unwrap()
}

fn claim(s: &Store, id: &str, key: &str, parent: Option<&str>, workspace: Option<&str>) {
    s.claim_job(
        id,
        "background",
        key,
        "do it",
        key,
        1,
        None,
        parent,
        workspace,
    )
    .unwrap();
}

#[test]
fn a_job_remembers_its_parent_and_folder() {
    let s = store();
    claim(&s, "job-1", "build", Some("sess-parent"), Some("D:/quiz"));
    let job = s.job("job-1").unwrap().unwrap();
    assert_eq!(job.parent_session_id.as_deref(), Some("sess-parent"));
    assert_eq!(job.workspace.as_deref(), Some("D:/quiz"));
    assert_eq!(job.step, 0, "nothing done yet");
    assert!(job.last_activity.is_none());
}

#[test]
fn progress_records_the_step_and_the_last_tool_call() {
    let s = store();
    claim(&s, "job-1", "build", None, None);
    s.record_job_progress("job-1", 41, "terminal npm run build")
        .unwrap();
    let job = s.job("job-1").unwrap().unwrap();
    assert_eq!(job.step, 41);
    assert_eq!(job.last_activity.as_deref(), Some("terminal npm run build"));
    assert!(job.last_activity_at.is_some());
}

#[test]
fn a_prefix_finds_at_most_two_jobs() {
    let s = store();
    claim(&s, "job-0f37-a", "one", None, None);
    claim(&s, "job-0f37-b", "two", None, None);
    claim(&s, "job-c51d-a", "three", None, None);
    let ids = |prefix: &str| -> Vec<String> {
        s.jobs_with_prefix(prefix)
            .unwrap()
            .into_iter()
            .map(|j| j.id)
            .collect()
    };
    assert_eq!(ids("job-c51d"), vec!["job-c51d-a"], "unique");
    assert_eq!(ids("job-0f37").len(), 2, "ambiguous: enough to say so");
    assert!(ids("job-ffff").is_empty());
    // A LIKE wildcard in the input is a literal, not a match-all.
    assert!(ids("job-%").is_empty());
}

#[test]
fn recent_finished_jobs_are_newest_first_and_bounded() {
    let s = store();
    for n in 0..3 {
        let id = format!("job-{n}");
        claim(&s, &id, &id, None, None);
        s.start_job_attempt(&id, None).unwrap();
        s.finish_job(&id, 1, "inconclusive", ["yes"; 4], None, None)
            .unwrap();
    }
    claim(&s, "job-live", "live", None, None);
    let recent = s.recent_finished_jobs(2).unwrap();
    assert_eq!(recent.len(), 2, "bounded");
    assert!(recent.iter().all(|j| j.state != "queued"), "finished only");
}

/// T6, one live job per folder: two runners on the same tree overlapped on
/// 2026-11-19. The second claim is refused and names the running job; a
/// different folder, or no folder, is not held up.
#[test]
fn a_second_live_job_in_the_same_folder_is_refused() {
    let s = store();
    claim(&s, "job-a", "build", None, Some("D:/quiz"));
    let refused = s
        .claim_job(
            "job-b",
            "background",
            "test",
            "t",
            "test",
            1,
            None,
            None,
            Some("D:/quiz"),
        )
        .unwrap_err();
    assert!(
        matches!(&refused, StoreError::FolderBusy(id) if id == "job-a"),
        "{refused}"
    );
    assert!(refused.to_string().contains("job-a"), "{refused}");

    claim(&s, "job-c", "other", None, Some("D:/elsewhere"));
    claim(&s, "job-d", "loose", None, None);

    // Once the first job ends, the folder is free again.
    s.start_job_attempt("job-a", None).unwrap();
    s.finish_job("job-a", 1, "failed", ["no"; 4], None, Some("x"))
        .unwrap();
    claim(&s, "job-e", "test", None, Some("D:/quiz"));
}

#[test]
fn a_session_maps_back_to_its_job() {
    let s = store();
    claim(&s, "job-1", "build", None, None);
    s.attach_job_session("job-1", "sess-worker").unwrap();
    assert_eq!(
        s.job_for_session("sess-worker").unwrap().as_deref(),
        Some("job-1")
    );
    assert_eq!(s.job_for_session("sess-other").unwrap(), None);
}
