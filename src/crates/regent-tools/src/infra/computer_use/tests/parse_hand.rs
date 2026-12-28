//! Every way to use the mouse, a held key, the levels and a window's place.
use super::*;
use crate::domain::levels::{Change, Dial};
use crate::infra::computer_use::parse::parse_action;
use crate::infra::computer_use::{Action, Button};
use serde_json::json;

fn kind(args: Value) -> ClickKind {
    match parse_action(&args).unwrap_or_else(|e| panic!("{args}: {e}")) {
        Action::Click { kind, .. } | Action::Drag { kind, .. } => kind,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_click_takes_a_button_held_keys_a_number_and_a_time() {
    let at = |more: Value| {
        let mut args = json!({"action": "click", "x": 1, "y": 2});
        for (key, value) in more.as_object().unwrap() {
            args[key] = value.clone();
        }
        args
    };
    assert_eq!(kind(at(json!({}))), ClickKind::LEFT);
    assert_eq!(kind(at(json!({"keys": "middle"}))).button, Button::Middle);
    assert_eq!(kind(at(json!({"amount": 3}))).times, 3);
    let held = kind(at(json!({"keys": "ctrl+back", "hold_ms": 500})));
    assert_eq!((held.button, held.hold_ms), (Button::Back, 500));
    assert_eq!(held.keys().count(), 1);
    assert_eq!(kind(at(json!({"action": "hover"}))), ClickKind::HOVER);
    let drag = json!({"action": "drag", "x": 1, "y": 2, "to_x": 3, "to_y": 4, "keys": "middle"});
    assert_eq!(kind(drag).button, Button::Middle);
    for wrong in [
        json!({"keys": "ctrl+w"}),
        json!({"amount": 9}),
        json!({"amount": 0}),
        json!({"hold_ms": 90_000}),
        json!({"hold_ms": -1}),
        json!({"hold_ms": "long"}),
    ] {
        assert!(parse_action(&at(wrong.clone())).is_err(), "{wrong}");
    }
}

#[test]
fn a_key_can_be_held() {
    let held = parse_action(&json!({"action": "key", "keys": "w+space", "hold_ms": 2000}));
    let combo = "w+space".to_owned();
    let hold_ms = 2000;
    assert_eq!(held, Ok(Action::Key { combo, hold_ms }));
}

#[test]
fn a_window_and_a_level_are_told_where_to_go() {
    let to = |mut args: Value| {
        args["action"] = json!("place");
        args["window_id"] = json!(7);
        parse_action(&args).map(|action| match action {
            Action::Place { window_id: 7, to } => to,
            other => panic!("{other:?}"),
        })
    };
    let named = |words: &str| Place::named(words).unwrap();
    assert_eq!(to(json!({"direction": "left"})), Ok(named("left")));
    let size = Some((800, 600));
    let at = Some((5, -6));
    assert_eq!(
        to(json!({"x": 5, "y": -6, "direction": "800x600"})),
        Ok(Place::At { at, size })
    );
    let size = None;
    assert_eq!(to(json!({"x": 5, "y": -6})), Ok(Place::At { at, size }));
    for wrong in [
        json!({}),
        json!({"direction": "monday"}),
        json!({"x": 5}),
        json!({"x": 5, "y": 6, "direction": "left"}),
    ] {
        assert!(to(wrong.clone()).is_err(), "{wrong}");
    }
    let level = |args: Value| match parse_action(&args) {
        Ok(Action::Level { dial, change }) => (dial, change),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        level(json!({"action": "volume", "amount": 40})),
        (Dial::Volume, Change::To(40))
    );
    assert_eq!(
        level(json!({"action": "brightness", "direction": "down"})),
        (Dial::Brightness, Change::By(-10))
    );
    let reads = parse_action(&json!({"action": "volume"})).unwrap();
    assert!(!reads.is_mutating(), "only told: nothing to ask about");
    assert!(parse_action(&json!({"action": "volume", "amount": 200})).is_err());
}
