//! A job's origin and progress, and finding it again by the id a person or the
//! model has in hand (often shortened).

use super::*;
use regent_store::Store;
use std::sync::Arc;

fn ledger() -> JobLedger {
    JobLedger::new(Arc::new(Store::open_in_memory().unwrap()))
}

#[test]
fn a_claim_records_where_the_job_came_from() {
    let led = ledger();
    let origin = JobOrigin {
        parent_session: Some("sess-chat".into()),
        workspace: Some("D:/quiz".into()),
        ..Default::default()
    };
    let (id, created) = led
        .claim_from(
            "background",
            "build",
            "do it",
            JobLimits::default(),
            &origin,
        )
        .unwrap();
    assert!(created);
    let job = led.find(&id).unwrap();
    assert_eq!(job.parent_session_id.as_deref(), Some("sess-chat"));
    assert_eq!(job.workspace.as_deref(), Some("D:/quiz"));
}

#[test]
fn find_takes_a_unique_prefix_and_refuses_an_ambiguous_one() {
    let led = ledger();
    // Same label twice: both ids share the label's hash, so that hash alone is
    // ambiguous. The first is finished so the key is free for the second.
    let (first, _) = led
        .claim("background", "build", "x", JobLimits::default())
        .unwrap();
    led.start(&first, None);
    led.fail(&first, 1, "boom");
    let (second, _) = led
        .claim("background", "build", "x", JobLimits::default())
        .unwrap();
    let (other, _) = led
        .claim("background", "deck", "x", JobLimits::default())
        .unwrap();

    assert_eq!(led.find(&other[..12]).unwrap().id, other, "unique prefix");
    assert_eq!(
        led.find(&second).unwrap().id,
        second,
        "a full id always wins"
    );
    let shared = &first[..20]; // "job-" + the 16-hex hash both share
    assert!(second.starts_with(shared));
    let refusal = led.find(shared).unwrap_err();
    assert!(refusal.contains("more than one"), "{refusal}");
    let missing = led.find("job-nope").unwrap_err();
    assert!(missing.contains("no job"), "{missing}");
}

#[test]
fn progress_is_readable_back() {
    let led = ledger();
    let (id, _) = led
        .claim("background", "build", "x", JobLimits::default())
        .unwrap();
    led.progress(&id, 3, "write_file src/play.tsx");
    let job = led.find(&id).unwrap();
    assert_eq!(job.step, 3);
    assert_eq!(
        job.last_activity.as_deref(),
        Some("write_file src/play.tsx")
    );
}
