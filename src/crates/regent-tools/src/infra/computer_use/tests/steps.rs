//! Several actions planned from one look: each is checked against what the
//! one before it left in front (fake backend, eyes and front window).
use crate::domain::steps::Steps;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;
use std::sync::atomic::Ordering;

const CLICK: &str = r#"{"action": "click", "x": 5, "y": 5}"#;
const TYPE: &str = r#"{"action": "type", "text": "Ana"}"#;
const FOCUS: &str = r#"{"action": "focus_window", "window_id": 7}"#;

#[tokio::test]
async fn steps_in_one_window_all_run_and_only_the_last_is_looked_at() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    for (args, more) in [(CLICK, true), (TYPE, true), (CLICK, false)] {
        let out = rig.act(args, &steps.then(more)).await;
        assert_eq!(out["ok"], true, "{out}");
        assert!(rig.sent().is_some());
        assert_eq!(rig.reads(), u64::from(!more), "nobody reads one between");
    }
}

#[tokio::test]
async fn a_new_window_in_front_ends_the_list_with_a_look_at_it() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    rig.act(CLICK, &steps.then(true)).await;
    rig.sent();
    rig.desk.window.store(2, Ordering::SeqCst);
    let out = rig.act(TYPE, &steps.then(true)).await;
    let why = out["not_done"].as_str().unwrap_or_default();
    assert!(why.contains("mail"), "names what is in front: {out}");
    assert_eq!(rig.sent(), None, "nothing was typed into it");
    // The model has to look before it plans again; that call is saved.
    assert_eq!(out["vision"]["analysis"], "the Next page");
}

#[tokio::test]
async fn a_step_waits_for_what_the_one_before_it_set_off() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes {
        busy_ms: 450,
        ..FakeEyes::new()
    });
    let steps = Steps::default();
    rig.act(CLICK, &steps.then(true)).await;
    assert!(rig.eyes.born.elapsed().as_millis() < 300);
    rig.act(TYPE, &steps.then(true)).await;
    let after_click = rig.eyes.born.elapsed().as_millis();
    assert!(after_click >= 450, "typed after {after_click} ms");
    // Typed text sets nothing off, so nothing is waited for.
    let frames = rig.eyes.frames.load(Ordering::SeqCst);
    rig.act(CLICK, &steps.then(true)).await;
    assert_eq!(rig.eyes.frames.load(Ordering::SeqCst), frames);
}

// A house of 17 strokes took 11 s, 250 ms of each spent waiting (2026-12-27).
#[tokio::test]
async fn the_strokes_of_a_drawing_follow_one_another_at_once() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    let stroke = r#"{"action": "drag", "x": 5, "y": 5, "to_x": 60, "to_y": 60}"#;
    for _ in 0..5 {
        assert_eq!(rig.act(stroke, &steps.then(true)).await["ok"], true);
    }
    assert_eq!(rig.eyes.frames.load(Ordering::SeqCst), 0);
    // Another tool is only chosen once the sheet holds still.
    rig.act(CLICK, &steps.then(true)).await;
    assert!(rig.eyes.frames.load(Ordering::SeqCst) > 1);
}

#[tokio::test]
async fn a_window_chosen_on_purpose_carries_on() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    rig.act(CLICK, &steps.then(true)).await;
    // An action with an address never depends on what is in front.
    rig.desk.window.store(7, Ordering::SeqCst);
    assert_eq!(rig.act(FOCUS, &steps.then(true)).await["ok"], true);
    assert_eq!(rig.act(TYPE, &steps.then(false)).await["ok"], true);
}

#[tokio::test]
async fn after_opening_an_app_nothing_is_typed_blind() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    steps.lose_track();
    let out = rig.act(TYPE, &steps.then(false)).await;
    assert!(out["not_done"].is_string(), "{out}");
    assert_eq!(rig.sent(), None);
    assert_eq!(rig.reads(), 1);
    // A new answer was planned from that look.
    assert_eq!(rig.act(TYPE, &Steps::default()).await["ok"], true);
}

/// A video: it never holds still.
fn playing() -> FakeEyes {
    FakeEyes {
        busy_ms: 60_000,
        ..FakeEyes::new()
    }
}

// "Skip ahead" in a playing video: 20 presses took 23 s, as each waited a
// second for a picture that never held still (2026-12-26).
#[tokio::test]
async fn keys_that_only_move_follow_one_another_at_once() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(playing());
    let steps = Steps::default();
    for _ in 0..20 {
        let out = rig
            .act(r#"{"action": "key", "keys": "right"}"#, &steps.then(true))
            .await;
        assert_eq!(out["ok"], true, "{out}");
    }
    assert!(rig.eyes.born.elapsed().as_millis() < 500);
    // What they moved to is waited for before anything else.
    rig.act(CLICK, &steps.then(true)).await;
    assert!(rig.eyes.born.elapsed().as_millis() >= 1000);
}

#[tokio::test]
async fn a_screen_that_never_holds_still_is_waited_for_once() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(playing());
    let steps = Steps::default();
    for _ in 0..5 {
        rig.act(CLICK, &steps.then(true)).await;
    }
    let took = rig.eyes.born.elapsed().as_millis();
    assert!(
        // A second each would be five; on a busy computer it took 2.8.
        (1500..4000).contains(&took),
        "1 s, then a quarter each: {took} ms"
    );
}
