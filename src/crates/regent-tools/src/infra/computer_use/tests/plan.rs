use super::*;

const MIDDLE: (i32, i32) = (500, 400);

fn planned(action: Action) -> Plan {
    plan(&action, MIDDLE, None).unwrap()
}

fn click(kind: ClickKind) -> Vec<Event> {
    let mut plan = planned(Action::Click { x: 10, y: 20, kind });
    assert_eq!(plan.batches.len(), 1, "one go: nothing may slip in between");
    plan.batches.remove(0)
}

#[test]
fn a_click_moves_there_and_lets_go_again() {
    let button = |button, down| Event::Button { button, down };
    let (l, r) = (Button::Left, Button::Right);
    let at = Event::Move { x: 10, y: 20 };
    let left = [button(l, true), button(l, false)];
    assert_eq!(click(ClickKind::LEFT), [&[at][..], &left].concat());
    assert_eq!(click(ClickKind::DOUBLE), [&[at][..], &left, &left].concat());
    assert_eq!(
        click(ClickKind::RIGHT),
        [at, button(r, true), button(r, false)]
    );
}

#[test]
fn a_scroll_happens_in_the_middle_of_the_window_unless_told_where() {
    let scroll = |at| {
        planned(Action::Scroll {
            at,
            across: false,
            notches: -3,
        })
    };
    let notch = Event::Wheel {
        across: false,
        notches: -1,
    };
    assert_eq!(
        scroll(None).batches,
        [[Event::Move { x: 500, y: 400 }, notch, notch, notch]]
    );
    assert_eq!(
        scroll(Some((7, 8))).batches[0][0],
        Event::Move { x: 7, y: 8 }
    );
}

#[test]
fn a_drag_holds_the_button_all_the_way() {
    let plan = planned(Action::Drag {
        from: (0, 100),
        to: (200, 50),
        kind: ClickKind::LEFT,
    });
    let events: Vec<_> = plan.batches.concat();
    assert_eq!(events[0], Event::Move { x: 0, y: 100 });
    assert_eq!(
        events[1],
        Event::Button {
            button: Button::Left,
            down: true
        }
    );
    assert_eq!(events[events.len() - 2], Event::Move { x: 200, y: 50 });
    assert_eq!(
        events[events.len() - 1],
        Event::Button {
            button: Button::Left,
            down: false
        }
    );
    assert!(
        events.len() > 6 && !plan.gap.is_zero(),
        "apps want to see it move"
    );
}

#[test]
fn text_is_typed_as_characters_a_chunk_at_a_time() {
    let plan = planned(Action::Type {
        text: "a".repeat(100),
    });
    let sizes: Vec<_> = plan.batches.iter().map(Vec::len).collect();
    assert_eq!(sizes, [80, 80, 40], "down and up for each");
    // `+` and `%` are only characters; Enter and Tab are keys, once each.
    let typed = planned(Action::Type {
        text: "+%\r\n\t".into(),
    })
    .batches
    .concat();
    let downs: Vec<_> = typed
        .into_iter()
        .filter(|e| e.release().is_some())
        .collect();
    let unit = |c: char| Event::Unit {
        unit: c as u16,
        down: true,
    };
    let key = |vk| Event::Key { vk, down: true };
    assert_eq!(downs, [unit('+'), unit('%'), key(0x0D), key(0x09)]);
    // An emoji is two units.
    assert_eq!(
        planned(Action::Type {
            text: "🙂".into()
        })
        .batches[0]
            .len(),
        4
    );
    assert!(
        planned(Action::Type {
            text: String::new()
        })
        .batches
        .is_empty()
    );
}

#[test]
fn a_shortcut_goes_in_one_go_but_the_windows_key_is_held_first() {
    let key = |vk, down| Event::Key { vk, down };
    let plan = planned(Action::Key {
        combo: "ctrl+shift+t".into(),
        hold_ms: 0,
    });
    assert_eq!(
        plan.batches,
        [[
            key(0x11, true),
            key(0x10, true),
            key(0x54, true),
            key(0x54, false),
            key(0x10, false),
            key(0x11, false),
        ]]
    );
    let plan = planned(Action::Key {
        combo: "win+r".into(),
        hold_ms: 0,
    });
    assert_eq!(plan.batches.len(), 4, "one event at a time");
    assert_eq!(plan.gap, WIN_GAP);
}

#[test]
fn whatever_is_still_pressed_is_known() {
    // What a stopped turn leaves behind is let go when `Held` is dropped.
    let mut held = Vec::new();
    for event in [
        Event::Key {
            vk: 0x5B,
            down: true,
        },
        Event::Key {
            vk: 0x52,
            down: true,
        },
        Event::Key {
            vk: 0x52,
            down: false,
        },
    ] {
        track(&mut held, event);
    }
    assert_eq!(
        held,
        [Event::Key {
            vk: 0x5B,
            down: false
        }]
    );
}

#[test]
fn the_users_mouse_is_put_back_in_the_same_breath() {
    let home = Some((900, 700));
    let kind = ClickKind::LEFT;
    let there = |action| plan(&action, MIDDLE, home).unwrap();
    let click = there(Action::Click { x: 1, y: 2, kind });
    assert_eq!(click.batches.len(), 1, "nothing of theirs gets in between");
    let back = Event::Move { x: 900, y: 700 };
    assert_eq!(click.batches[0].last(), Some(&back));
    // A drag has to let go before the mouse may leave: `run` takes it back.
    let drag = there(Action::Drag {
        from: (0, 0),
        to: (9, 9),
        kind: ClickKind::LEFT,
    });
    assert!(!drag.batches.concat().contains(&back));
}
