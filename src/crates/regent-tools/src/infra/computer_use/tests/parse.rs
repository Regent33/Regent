use super::aim::Aim;
use super::parse::*;
use super::*;
use serde_json::json;

#[test]
fn parses_each_action() {
    assert_eq!(
        parse_action(&json!({"action": "screenshot"})).unwrap(),
        Action::Screenshot
    );
    assert_eq!(
        parse_action(&json!({"action": "click", "x": 10, "y": 20})).unwrap(),
        Action::Click {
            x: 10,
            y: 20,
            kind: ClickKind::LEFT
        }
    );
    assert!(parse_action(&json!({"action": "click"})).is_err());
    assert!(parse_action(&json!({"action": "bogus"})).is_err());
    assert_eq!(
        parse_action(&json!({"action": "list_windows"})).unwrap(),
        Action::ListWindows
    );
    assert_eq!(
        parse_action(&json!({"action": "focus_window", "window_id": 42})).unwrap(),
        Action::FocusWindow { window_id: 42 }
    );
    assert_eq!(
        parse_action(&json!({"action": "close_window", "window_id": 42})).unwrap(),
        Action::CloseWindow { window_id: 42 }
    );
    assert_eq!(
        parse_action(&json!({"action": "list_tabs", "window_id": 42})).unwrap(),
        Action::ListTabs { window_id: 42 }
    );
    assert_eq!(
        parse_action(&json!({
            "action": "close_tab", "window_id": 42, "target": "Regent issue"
        }))
        .unwrap(),
        Action::CloseTab {
            window_id: 42,
            target: "Regent issue".into()
        }
    );
    assert_eq!(
        parse_action(&json!({
            "action": "select_tab", "window_id": 42, "target": "Regent issue"
        }))
        .unwrap(),
        Action::SelectTab {
            window_id: 42,
            target: "Regent issue".into()
        }
    );
    assert!(parse_action(&json!({"action": "close_window"})).is_err());
    // Which tab to switch to has to be said; to close, the current one will do.
    assert!(parse_action(&json!({"action": "select_tab", "window_id": 42})).is_err());
    assert_eq!(
        parse_action(&json!({"action": "close_tab", "window_id": 42})),
        Ok(Action::CloseTab {
            window_id: 42,
            target: String::new()
        })
    );
    assert!(parse_action(&json!({"action": "select_tab", "window_id": 42})).is_err());
}

/// Live, 2026-10-18: a screenshot taken without a question came back
/// `"vision": null`, and the model took it again, twice, before finding
/// vision_analyze. A screenshot is always looked at.
#[test]
fn a_screenshot_is_always_looked_at() {
    assert_eq!(
        screen_question(&json!({"action": "screenshot", "question": " What formula? "})),
        "What formula?"
    );
    for args in [
        json!({"action": "screenshot"}),
        json!({"action": "screenshot", "question": "  "}),
    ] {
        let look = screen_question(&args);
        assert!(look.contains("transcribe"), "{look}");
    }
}

#[test]
fn a_click_can_name_its_target_instead_of_giving_coordinates() {
    let args = json!({"action": "click", "target": "Next", "name": "Next"});
    // The coordinates are filled in at click time, from a fresh look.
    assert_eq!(
        parse_action(&args).unwrap(),
        Action::Click {
            x: 0,
            y: 0,
            kind: ClickKind::LEFT
        }
    );
    assert_eq!(
        click_target(&args),
        Some(Aim {
            target: "Next".into(),
            name: Some("Next".into()),
            to: None,
            placed: false,
        })
    );
    // Some models write the label as `name`; a place that came along is kept.
    let named = json!({"action": "click", "name": "List", "x": 3, "y": 4});
    let aim = click_target(&named).unwrap();
    assert_eq!((aim.target.as_str(), aim.placed), ("List", true));
    assert!(matches!(
        parse_action(&named),
        Ok(Action::Click { x: 3, y: 4, .. })
    ));
    // Coordinates alone are as they were; a blank target is no target.
    assert_eq!(
        click_target(&json!({"action": "click", "x": 1, "y": 2})),
        None
    );
    assert!(parse_action(&json!({"action": "click", "target": "  "})).is_err());
    // `target` names a tab for the tab actions: not an aim.
    let tab = json!({"action": "select_tab", "window_id": 1, "target": "docs"});
    assert_eq!(click_target(&tab), None);
}

#[test]
fn the_mouse_can_scroll_drag_and_use_its_other_clicks() {
    let parse = |args| parse_action(&args);
    for (action, kind) in [
        ("double_click", ClickKind::DOUBLE),
        ("right_click", ClickKind::RIGHT),
    ] {
        let at = parse(json!({"action": action, "x": 3, "y": 4}));
        assert_eq!(at.unwrap(), Action::Click { x: 3, y: 4, kind });
        assert!(click_target(&json!({"action": action, "target": "Next"})).is_some());
    }
    // Down a little by default, where the window in front is.
    let scroll = |at, across, notches| {
        Ok(Action::Scroll {
            at,
            across,
            notches,
        })
    };
    assert_eq!(parse(json!({"action": "scroll"})), scroll(None, false, -5));
    let left = json!({"action": "scroll", "direction": "left", "amount": 2, "x": 7, "y": 8});
    assert_eq!(parse(left), scroll(Some((7, 8)), true, -2));
    let lots = json!({"action": "scroll", "direction": "up", "amount": 9999});
    assert_eq!(parse(lots), scroll(None, false, 50));
    assert!(parse(json!({"action": "scroll", "direction": "sideways"})).is_err());
    assert!(
        parse(json!({"action": "scroll", "x": 7})).is_err(),
        "half a point"
    );

    let drag = json!({"action": "drag", "x": 1, "y": 2, "to_x": 3, "to_y": 4});
    assert_eq!(
        parse(drag),
        Ok(Action::Drag {
            from: (1, 2),
            to: (3, 4),
            kind: ClickKind::LEFT,
        })
    );
    assert!(parse(json!({"action": "drag", "x": 1, "y": 2})).is_err());
    // Straight across when one of the two is left out, whatever it is called.
    for (end, to) in [
        (json!({"to_x": 9}), (9, 2)),
        (json!({"to_x": 9, "y_to": 7}), (9, 7)),
    ] {
        let mut line = json!({"action": "drag", "x": 1, "y": 2});
        line.as_object_mut()
            .unwrap()
            .extend(end.as_object().unwrap().clone());
        assert!(matches!(parse(line), Ok(Action::Drag { to: at, .. }) if at == to));
    }
    let named = json!({"action": "drag", "target": "the file", "to_target": "Trash"});
    assert!(parse(named.clone()).is_ok());
    assert_eq!(click_target(&named).unwrap().to.as_deref(), Some("Trash"));
    // Half of it named is not a drag.
    assert!(parse(json!({"action": "drag", "target": "the file"})).is_err());
}

#[test]
fn a_drag_goes_along_a_path_or_says_what_is_wrong_with_it() {
    let two = parse_action(&json!({"action": "drag", "path": "M1 2L9 2M5 5L6 6", "keys": "right"}));
    let Ok(Action::Trace { lines, kind }) = two else {
        panic!("{two:?}")
    };
    assert_eq!((lines.len(), kind.button), (2, Button::Right));
    assert_eq!(lines[0], [(16, 32), (144, 32)]);
    // A name by hand needs its box.
    let nowhere = parse_action(&json!({"action": "sign", "text": "Ana", "x": 1, "y": 2}));
    assert!(nowhere.unwrap_err().contains("give the box"));
    #[cfg(windows)]
    assert!(matches!(
        parse_action(&json!({"action": "sign", "text": "Ana", "x": 1, "y": 2, "to_x": 300, "to_y": 90})),
        Ok(Action::Trace { lines, .. }) if lines.len() >= 2
    ));
    let wrong = parse_action(&json!({"action": "drag", "path": "M1 2 L9"})).unwrap_err();
    assert!(wrong.contains("M1 2 L9"), "{wrong}");
}

#[test]
fn a_control_is_set_by_its_name_or_its_place() {
    let set = |args: serde_json::Value| parse_action(&args);
    let named = set(json!({"action": "set", "target": " City ", "text": "Cebu"})).unwrap();
    assert_eq!(named.label(), r#"set "City" to "Cebu""#);
    let there = set(json!({"action": "set", "x": 4, "y": 5, "text": 7})).unwrap();
    assert!(matches!(there, Action::Set { at: Some((4, 5)), value, .. } if value == "7"));
    // The one that was just clicked.
    let here = set(json!({"action": "set", "text": "Cebu"})).unwrap();
    assert!(matches!(&here, Action::Set { target, at: None, .. } if target.is_empty()));
    assert_eq!(here.label(), r#"set it to "Cebu""#);
    assert!(
        set(json!({"action": "set", "target": "City"}))
            .unwrap_err()
            .contains("text")
    );
}
