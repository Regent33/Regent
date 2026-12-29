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
        json!({"action": "click", "then": vec![step.clone(); 60]})
    ));
    // A list within a list is one list.
    let nested = json!({"action": "click", "x": 1, "y": 1, "then": [
        {"action": "key", "keys": "f2", "then": [step.clone()]}, step.clone()]});
    let all = steps(&nested).unwrap().unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(
        (&all[1], &all[2]),
        (&json!({"action": "key", "keys": "f2"}), &step)
    );
    // What comes after a look has to be planned from it.
    assert!(refused(json!({"action": "screenshot", "then": [step]})));
}

#[tokio::test]
async fn a_key_pressed_many_times_is_one_step() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    // Something moves at each of them.
    let rig = Rig::new(FakeEyes {
        busy_ms: 60_000,
        ..FakeEyes::new()
    });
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

#[test]
fn a_drag_along_a_path_is_a_drawing_even_alone() {
    let sign = json!({"action": "drag", "path": "M1 1C2 9 9 2 9 9", "say": "Signed it."});
    let all = steps(&sign).unwrap().unwrap();
    assert_eq!(all.len(), 1);
    assert!(draws(&all) && all[0].get("say").is_none(), "{all:?}");
    assert!(steps(&all[0]).is_none(), "taken apart once");
}

/// Written as a step of its own, it was "unknown action" and the end of the
/// list (2026-12-28).
#[test]
fn words_written_as_a_last_step_are_the_words_of_the_call() {
    let call = |last: Value| {
        steps(
            &json!({"action": "click", "x": 1, "y": 1, "then": [{"action": "key", "keys": "enter"}, last]}),
        )
    };
    for last in [
        json!({"action": "say", "say": "Sent."}),
        json!({"action": "say", "text": "Sent."}),
    ] {
        let all = call(last).unwrap().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(
            all[1],
            json!({"action": "key", "keys": "enter", "say": "Sent."})
        );
    }
    assert!(
        steps(&json!({"action": "say", "say": "Hi", "then": []}))
            .unwrap()
            .is_err()
    );
    // The screen is waited for as it is.
    assert_eq!(call(json!({"action": "wait"})).unwrap().unwrap().len(), 2);
    let looked = call(json!({"action": "look", "question": "Is it sent?"}));
    assert_eq!(looked.unwrap().unwrap()[2]["action"], "screenshot");
}

/// Left and down, sixty times into a game where neither moved anything any more.
#[tokio::test]
async fn keys_that_move_nothing_are_not_pressed_on_and_on() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let press = r#"{"action": "key", "keys": "down", "amount": 30, "look": false}"#;
    let out = rig.act(press, &Steps::default()).await;
    let why = out["not_done"].as_str().unwrap_or_default();
    assert!(why.contains("changed nothing"), "{out}");
    assert_eq!(
        rig.backend.all.lock().unwrap().len(),
        5,
        "and then it looks"
    );
}

#[tokio::test]
async fn a_signature_is_written_and_not_scribbled() {
    let _guard = human::TEST_INPUT.lock().await;
    human::rearm();
    let rig = Rig::new(FakeEyes::new());
    let ctx = rig.ctx().with_steps(Steps::default());
    ctx.outside().owner_said("Sign it with a curly Ana");
    let scribble = r#"{"action": "drag", "path": "M1 1C2 9 9 2 9 9", "look": false}"#;
    let out = rig.run(scribble, &ctx).await;
    assert!(
        out["error"].as_str().unwrap().contains("action sign"),
        "{out}"
    );
    assert!(rig.backend.all.lock().unwrap().is_empty());
    // Said once: a line under the name may be meant.
    assert_eq!(rig.run(scribble, &ctx).await["ok"], true);
}
