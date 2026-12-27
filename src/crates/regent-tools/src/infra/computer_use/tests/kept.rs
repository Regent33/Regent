use super::super::ClickKind;
use super::*;

/// Hidden windows are on the left half of the screen.
fn at(x: i32, _: i32) -> isize {
    if x < 100 { 7 } else { 8 }
}

#[test]
fn a_hidden_app_is_not_touched_in_any_way() {
    let click = |x| Action::Click {
        x,
        y: 1,
        kind: ClickKind::LEFT,
    };
    let scroll = |at| Action::Scroll {
        at,
        across: false,
        notches: 1,
    };
    let drag = |from, to| Action::Drag {
        from,
        to,
        kind: ClickKind::LEFT,
    };
    let typing = Action::Type { text: "hi".into() };
    let key = Action::Key {
        combo: "enter".into(),
        hold_ms: 0,
    };
    let (kept, theirs, other) = (&[7], 7, 8);
    for refused in [
        Action::FocusWindow { window_id: 7 },
        Action::CloseWindow { window_id: 7 },
        Action::ListTabs { window_id: 7 },
        click(1),
        scroll(Some((1, 1))),
        // Something dropped into it, or taken out of it.
        drag((1, 1), (200, 1)),
        drag((200, 1), (1, 1)),
    ] {
        assert!(touches(&refused, kept, other, at), "{refused:?}");
    }
    for keys in [&typing, &key, &scroll(None)] {
        assert!(touches(keys, kept, theirs, at), "{keys:?}");
        assert!(!touches(keys, kept, other, at), "{keys:?}");
    }
    for fine in [
        Action::FocusWindow { window_id: 8 },
        click(200),
        scroll(Some((200, 1))),
        drag((200, 1), (300, 1)),
    ] {
        assert!(!touches(&fine, kept, other, at), "{fine:?}");
    }
}
