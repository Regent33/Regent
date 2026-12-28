//! Unit tests for `loop_guard`.
use super::{Call, LoopGuard};

fn call(name: &str, args: &str) -> Call {
    (name.to_owned(), args.to_owned())
}

#[test]
fn a_repeated_lookup_is_skipped_but_a_new_one_runs() {
    let mut guard = LoopGuard::default();
    let first = [
        call("current_time", "{}"),
        call("skill_view", r#"{"name":"a"}"#),
    ];
    assert_eq!(guard.repeats(&first), [false, false]);
    let next = [
        call("current_time", "{}"),
        call("skill_view", r#"{"name":"b"}"#),
    ];
    assert_eq!(guard.repeats(&next), [true, false]);
    assert!(!guard.stuck(), "one new call keeps the turn going");
}

#[test]
fn work_that_repeats_still_runs() {
    let mut guard = LoopGuard::default();
    let test = [call("terminal", r#"{"command":"cargo test"}"#)];
    guard.repeats(&test);
    assert_eq!(
        guard.repeats(&test),
        [false],
        "a re-run after an edit is real work"
    );
    assert!(!guard.stuck());
}

// The live loop: alternating batches of nothing but repeats.
#[test]
fn two_rounds_of_only_repeats_end_the_turn() {
    let mut guard = LoopGuard::default();
    let a = [
        call("current_time", "{}"),
        call("skill_view", r#"{"name":"x"}"#),
    ];
    let b = [
        call("current_time", "{}"),
        call("load_tools", r#"{"names":["terminal"]}"#),
    ];
    guard.repeats(&a);
    guard.repeats(&b);
    guard.repeats(&a);
    assert!(!guard.stuck());
    guard.repeats(&b);
    assert!(guard.stuck());
}

#[test]
fn many_repeats_mixed_with_new_calls_end_the_turn() {
    let mut guard = LoopGuard::default();
    guard.repeats(&[call("current_time", "{}")]);
    for i in 0..8 {
        assert!(!guard.stuck(), "after {i} repeats");
        guard.repeats(&[
            call("current_time", "{}"),
            call("skill_view", &format!("{i}")),
        ]);
    }
    assert!(guard.stuck());
}

#[test]
fn the_third_identical_single_call_in_a_row_is_a_doom_loop() {
    let mut guard = LoopGuard::default();
    let batch = [call("terminal", r#"{"command":"ls"}"#)];
    assert!(!guard.doom_loop(&batch));
    assert!(!guard.doom_loop(&batch));
    assert!(guard.doom_loop(&batch));
    assert!(!guard.doom_loop(&[call("terminal", r#"{"command":"pwd"}"#)]));
}

/// Critic round 1 (2026-10-25): a write never clears `seen`, so a persona read
/// repeated after `update_persona` was skipped and pointed at stale content.
#[test]
fn a_persona_read_after_a_write_runs_again() {
    let mut guard = LoopGuard::default();
    let read = [call("read_persona", r#"{"target":"user.goals"}"#)];
    guard.repeats(&read);
    guard.repeats(&[call(
        "update_persona",
        r#"{"target":"user.goals","action":"append","text":"Ship Create"}"#,
    )]);
    assert_eq!(
        guard.repeats(&read),
        [false],
        "the re-read must see the write"
    );
}
