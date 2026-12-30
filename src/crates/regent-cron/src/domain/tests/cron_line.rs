//! Cron lines: what is read, what is refused, and the next time by this
//! computer's own clock.

use crate::domain::entities::{CronJob, Schedule};
use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

/// Local wall time to seconds: the tests hold in every time zone.
fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> f64 {
    Local
        .with_ymd_and_hms(year, month, day, hour, minute, 0)
        .earliest()
        .unwrap()
        .timestamp() as f64
}

fn next(line: &str, now: f64) -> DateTime<Local> {
    let after = Schedule::parse(line).unwrap().next_after(now).unwrap();
    assert!(after > now, "{line}: strictly later");
    Local.timestamp_opt(after as i64, 0).unwrap()
}

fn stamp(t: DateTime<Local>) -> (i32, u32, u32, u32, u32) {
    (t.year(), t.month(), t.day(), t.hour(), t.minute())
}

#[test]
fn weekdays_skip_the_weekend() {
    // 26 December 2026 is a Saturday.
    let saturday = at(2026, 12, 26, 9, 0);
    let monday = (2026, 12, 28, 7, 30);
    assert_eq!(stamp(next("30 7 * * 1-5", saturday)), monday);
    assert_eq!(stamp(next("30 7 * * MON-FRI", saturday)), monday);
    assert_eq!(
        stamp(next("30 7 * * 1-5", at(2026, 12, 28, 7, 30))),
        (2026, 12, 29, 7, 30),
        "the minute it just ran is over"
    );
    // Sunday is 0 and 7.
    assert_eq!(
        next("0 9 * * 0", saturday).day(),
        next("0 9 * * 7", saturday).day()
    );
}

#[test]
fn lists_steps_and_months() {
    let noon = at(2026, 12, 26, 12, 1);
    assert_eq!(stamp(next("*/15 * * * *", noon)), (2026, 12, 26, 12, 15));
    assert_eq!(stamp(next("0 9,17 * * *", noon)), (2026, 12, 26, 17, 0));
    assert_eq!(stamp(next("0 9 1 * *", noon)), (2027, 1, 1, 9, 0));
    assert_eq!(stamp(next("0 9 1 mar *", noon)), (2027, 3, 1, 9, 0));
    assert_eq!(stamp(next("0 9 29 2 *", noon)), (2028, 2, 29, 9, 0));
    // Both a day of the month and a weekday: either will do, as cron has it.
    assert_eq!(stamp(next("0 9 1 * 1", noon)), (2026, 12, 28, 9, 0));
}

#[test]
fn what_is_no_line_is_refused() {
    for bad in [
        "60 7 * * *",
        "0 24 * * *",
        "0 7 0 * *",
        "0 7 * 13 *",
        "0 7 * * 8",
        "0 7 * * fry",
        "0 7 * * 5-1",
        "*/0 * * * *",
        "0 7 * *",
        "every day at 7 please",
        "0 7 31 2 *",
    ] {
        assert!(Schedule::parse(bad).is_err(), "should refuse {bad}");
    }
}

#[test]
fn a_schedule_reads_back_as_it_was_written() {
    for text in [
        "90s",
        "30m",
        "2h",
        "1d",
        "daily 07:05",
        "@1000.5",
        "@1700000000",
    ] {
        assert_eq!(Schedule::parse(text).unwrap().to_string(), text);
    }
    let line = Schedule::parse("  30  7 * *  1-5 ").unwrap();
    assert_eq!(line.to_string(), "30 7 * * 1-5");
    // As the job file holds it.
    let kept = serde_json::to_string(&line).unwrap();
    assert_eq!(kept, r#"{"type":"cron","line":"30 7 * * 1-5"}"#);
    assert_eq!(serde_json::from_str::<Schedule>(&kept).unwrap(), line);
}

#[test]
fn words_in_any_language_are_refused_and_never_crash() {
    for text in ["5分", "每天", "é", "99999999999999999d"] {
        assert!(Schedule::parse(text).is_err(), "{text}");
    }
}

#[test]
fn a_job_takes_a_new_time() {
    let now = at(2026, 12, 26, 9, 0);
    let once = |when: f64| Schedule::OneShot { at_epoch: when };
    let mut job = CronJob::new("call", once(now + 60.0), "Call.", now).unwrap();

    // It ran, and is over: a new time brings it back.
    job.enabled = false;
    job.reschedule(once(now + 900.0), now + 300.0).unwrap();
    assert_eq!((job.enabled, job.next_run_at), (true, now + 900.0));

    // A time that is over is refused, and nothing changes.
    let refused = job.reschedule(once(now), now + 300.0).unwrap_err();
    assert!(refused.to_string().contains("in the past"), "{refused}");
    assert_eq!((job.enabled, job.next_run_at), (true, now + 900.0));

    // Switched off by hand it stays off.
    job.enabled = false;
    job.reschedule(Schedule::Every { seconds: 60 }, now + 300.0)
        .unwrap();
    assert_eq!((job.enabled, job.next_run_at), (false, now + 360.0));
}
