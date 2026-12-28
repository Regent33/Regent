//! The newest run of a scheduled job, and nobody else's.

use crate::infra::db::Store;

fn run(s: &Store, id: &str, kind: &str, label: &str) {
    s.claim_job(id, kind, label, "News?", id, 1, None, None, None)
        .unwrap();
}

#[test]
fn the_newest_run_of_this_job_and_what_came_of_it() {
    let s = Store::open_in_memory().unwrap();
    assert!(s.last_cron_run("job_a").unwrap().is_none(), "never ran");

    run(&s, "r1", "cron", "job_a");
    let first = s.start_job_attempt("r1", None).unwrap().unwrap();
    let facts = ["no", "unknown", "unknown", "unknown"];
    s.finish_job("r1", first, "failed", facts, None, Some("HTTP 402"))
        .unwrap();
    let last = s.last_cron_run("job_a").unwrap().unwrap();
    assert_eq!(last.state, "failed");
    assert_eq!(last.error.as_deref(), Some("HTTP 402"));

    // The next one takes its place at once, and others don't.
    run(&s, "r2", "cron", "job_a");
    run(&s, "r3", "cron", "job_b");
    run(&s, "r4", "background", "job_a");
    assert_eq!(s.last_cron_run("job_a").unwrap().unwrap().id, "r2");
}
