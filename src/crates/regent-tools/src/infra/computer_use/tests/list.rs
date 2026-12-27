//! A list of steps in one call (fake backend, eyes and front window).
use super::*;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;
use std::sync::atomic::Ordering;

const FILL: &str = r#"{"action": "click", "x": 5, "y": 5, "look": true, "then": [
    {"action": "key", "keys": "ctrl+a"}, {"action": "type", "text": "Ana"}, {"action": "key", "keys": "enter"}]}"#;

#[tokio::test]
async fn one_call_does_them_all_and_looks_once() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let out = rig.act(FILL, &Steps::default()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["action"], "press enter");
    let done: Vec<_> = out["steps_done"].as_array().unwrap().iter().collect();
    assert_eq!(done, ["click at (5, 5)", "press ctrl+a", "type \"Ana\""]);
    assert!(out.get("steps_never_done").is_none());
    assert_eq!(rig.reads(), 1, "the screen is read after the last one");
}

#[tokio::test]
async fn another_window_in_front_ends_it_there() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    assert_eq!(
        rig.act(r#"{"action": "click", "x": 5, "y": 5}"#, &steps.then(true))
            .await["ok"],
        true
    );
    rig.desk.window.store(2, Ordering::SeqCst);
    let out = rig.act(FILL, &steps.then(false)).await;
    assert!(out["not_done"].is_string(), "{out}");
    assert_eq!(out["steps_done"], serde_json::json!([]));
    assert_eq!(out["steps_never_done"], 3);
}

#[test]
fn what_the_call_says_of_the_whole_goes_to_the_last_step() {
    let call = json!({"action": "click", "x": 1, "y": 1, "say": "Saved it.", "look": false,
        "then": [{"action": "key", "keys": "ctrl+s"}]});
    let all = steps(&call).unwrap().unwrap();
    assert_eq!(all[0], json!({"action": "click", "x": 1, "y": 1}));
    assert_eq!(all[1]["say"], "Saved it.");
    assert_eq!(all[1]["look"], false);
    assert!(steps(&json!({"action": "click", "x": 1, "y": 1})).is_none());
}

#[test]
fn a_list_that_makes_no_sense_is_refused_before_anything_is_done() {
    let step = json!({"action": "key", "keys": "enter"});
    let refused = |call: Value| steps(&call).unwrap().is_err();
    assert!(refused(json!({"action": "click", "then": "enter"})));
    assert!(refused(json!({"action": "click", "then": ["enter"]})));
    assert!(refused(
        json!({"action": "click", "then": vec![step.clone(); 25]})
    ));
    assert!(refused(
        json!({"action": "click", "then": [{"action": "key", "then": [step.clone()]}]})
    ));
    // What comes after a look has to be planned from it.
    assert!(refused(json!({"action": "screenshot", "then": [step]})));
}

#[tokio::test]
async fn a_key_pressed_many_times_is_one_step() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let press = r#"{"action": "key", "keys": "right", "amount": 20, "look": false}"#;
    let out = rig.act(press, &Steps::default()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["steps_done"], json!(["press right, 19 times"]));
    let call = json!({"action": "click", "x": 1, "y": 1, "say": "Done.",
        "then": [{"action": "key", "keys": "down", "amount": 3}]});
    let all = steps(&call).unwrap().unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(all[2], json!({"action": "key", "keys": "down"}));
    assert_eq!(all[3]["say"], "Done.");
    assert!(steps(&json!({"action": "key", "keys": "volumeup", "amount": 10})).is_none());
    assert!(steps(&json!({"action": "scroll", "amount": 5})).is_none());
    assert!(steps(&json!({"action": "key", "keys": "right", "amount": 1})).is_none());
    assert!(
        steps(&json!({"action": "key", "keys": "right", "amount": 500}))
            .unwrap()
            .is_err()
    );
}

/// "I redrew the house with a roof, door, and windows", said of one whose roof
/// lay outside the sheet (the owner's call, 2026-12-27).
#[tokio::test]
async fn a_drawing_is_looked_at_before_anything_is_said_of_it() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let house = r#"{"action": "drag", "x": 1000, "y": 750, "to_x": 1500, "to_y": 1150, "look": false,
        "say": "I drew a house with a roof.",
        "then": [{"action": "drag", "x": 1000, "y": 750, "to_x": 1250, "to_y": 550}]}"#;
    let out = rig.act(house, &Steps::default()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert!(out.get("done").is_none(), "nothing was said yet: {out}");
    assert!(out["look_first"].as_str().unwrap().contains("Not said"));
    assert_eq!(out["vision"]["success"], true);
    assert_eq!(rig.reads(), 1, "one look, after the last line");
    // One drag moves something, and that can stand by itself.
    let all = steps(
        &json!({"action": "click", "x": 1, "y": 1, "say": "Moved it.",
        "then": [{"action": "drag", "x": 1, "y": 1, "to_x": 9, "to_y": 9}]}),
    );
    assert_eq!(all.unwrap().unwrap()[1]["say"], "Moved it.");
}
