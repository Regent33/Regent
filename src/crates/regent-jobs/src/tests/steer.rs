//! Messages and pauses, as the ledger keeps them.

use super::*;
use crate::application::{JobLimits, render_updates};
use regent_store::Store;
use std::sync::Arc;

fn running(kind: &str, timeout_secs: u64) -> (JobLedger, String) {
    let led = JobLedger::new(Arc::new(Store::open_in_memory().unwrap()));
    let limits = JobLimits {
        max_attempts: 1,
        timeout_secs: Some(timeout_secs),
    };
    let (id, _) = led.claim(kind, "check", "check it", limits).unwrap();
    led.start(&id, None);
    (led, id)
}

fn owner(text: &str) -> JobMessage {
    JobMessage {
        text: text.into(),
        by_owner: true,
        source: None,
    }
}

#[test]
fn messages_come_out_once_in_the_order_they_were_sent() {
    let (led, id) = running("background", 60);
    let passed_on = JobMessage {
        text: "two".into(),
        by_owner: false,
        source: Some("a web page".into()),
    };
    assert!(led.send_message(&id, &owner("one")));
    assert!(led.send_message(&id, &passed_on));
    assert_eq!(led.take_messages(&id), [owner("one"), passed_on]);
    assert!(led.take_messages(&id).is_empty());
}

/// A cron run doesn't look between its steps: saying yes would be a lie.
#[test]
fn only_a_live_background_worker_can_be_asked() {
    let (led, cron) = running("cron", 60);
    assert!(!led.send_message(&cron, &owner("hi")));
    assert!(!led.request_pause(&cron, true));
    let (led, id) = running("background", 60);
    led.fail(&id, 1, "boom");
    assert!(!led.send_message(&id, &owner("hi")));
    assert!(!led.request_pause(&id, true));
    assert!(!led.request_pause("job-none", true));
}

#[test]
fn the_time_limit_waits_while_a_job_is_paused_and_no_longer() {
    let (led, id) = running("background", 0);
    assert_eq!(led.time_left(&id), None, "over");
    assert!(led.request_pause(&id, true));
    assert_eq!(led.time_left(&id), None, "asked, but still on its step");
    led.set_held(&id, true);
    assert_eq!(led.time_left(&id), Some(LOOK_AGAIN));
    let before = led.find(&id).unwrap().deadline_at.unwrap();
    std::thread::sleep(Duration::from_millis(30));
    assert!(led.request_pause(&id, false));
    led.set_held(&id, false);
    let job = led.find(&id).unwrap();
    assert!(
        job.deadline_at.unwrap() >= before + 0.03,
        "moved by the wait"
    );
    assert!(!is_paused(&job));
}

/// Its process died while it was paused: it is interrupted, like any other.
#[test]
fn a_restart_ends_a_paused_job_as_interrupted() {
    let (led, id) = running("background", 60);
    led.request_pause(&id, true);
    led.set_held(&id, true);
    assert!(render_updates(&[], &led.live()).contains("- PAUSED"));
    led.recover_abandoned(0.0);
    let job = led.find(&id).unwrap();
    assert_eq!(job.state, "interrupted");
    assert!(!is_paused(&job));
}
