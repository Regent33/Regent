//! Who runs, told from the lock and the file. Starting and stopping the real
//! program is in `tests/gateway_live/switch.rs`.

use super::*;

#[test]
fn a_held_lock_means_it_runs_and_a_free_one_that_it_ended() {
    let home = tempfile::tempdir().unwrap();
    let home = home.path();
    assert_eq!(status(home).report, Report::default());

    let claim = Claim::take(home).unwrap().expect("nobody has it");
    assert_eq!(status(home).report.state, State::Starting);
    assert!(Claim::take(home).unwrap().is_none(), "one at a time");
    claim.tell(|report| {
        report.state = State::Running;
        report.apps = vec!["telegram".into()];
    });
    let now = status(home);
    assert_eq!(
        (now.report.state, now.pid),
        (State::Running, Some(std::process::id()))
    );

    drop(claim);
    // A program that another test starts just now has the lock too, until it
    // is on its way (a slow Mac, 2027-01-02).
    let free = || status(home).report.state != State::Running;
    let _ = (0..100).any(|_| {
        free() || {
            std::thread::sleep(std::time::Duration::from_millis(10));
            false
        }
    });
    let now = status(home);
    assert_eq!((now.report.state, now.pid), (State::Failed, None));
    assert_eq!(now.report.trouble.unwrap().code, "ended");
}

#[test]
fn why_it_failed_outlives_it() {
    let home = tempfile::tempdir().unwrap();
    let claim = Claim::take(home.path()).unwrap().unwrap();
    claim.fail(Trouble::new(
        "refused",
        Some("telegram"),
        "Unauthorized (401)",
    ));
    drop(claim);
    let trouble = status(home.path()).report.trouble.unwrap();
    assert_eq!(
        (trouble.code.as_str(), trouble.app.as_deref()),
        ("refused", Some("telegram"))
    );
}

/// This test's own number stands in the file, the way the old version wrote it.
#[test]
fn a_number_that_is_no_gateways_is_none() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("gateway.pid"),
        std::process::id().to_string(),
    )
    .unwrap();
    assert_eq!(status(home.path()).report.state, State::Stopped);
    assert_eq!(stop(home.path()).unwrap().report.state, State::Stopped);
}
