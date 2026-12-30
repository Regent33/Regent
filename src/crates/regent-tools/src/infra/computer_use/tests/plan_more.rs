//! Held keys and buttons, and the other ways to click and drag.
use super::*;

const MIDDLE: (i32, i32) = (500, 400);

fn planned(action: Action) -> Plan {
    plan(&action, MIDDLE, None).unwrap()
}

fn click(kind: ClickKind) -> Vec<Event> {
    planned(Action::Click { x: 10, y: 20, kind })
        .batches
        .concat()
}

fn using(keys: &str) -> ClickKind {
    ClickKind::LEFT.using(keys).unwrap()
}

#[test]
fn keys_are_held_around_a_click_and_let_go_in_the_same_breath() {
    let key = |vk, down| Event::Key { vk, down };
    let button = |down| Event::Button {
        button: Button::Middle,
        down,
    };
    assert_eq!(
        click(using("ctrl+shift+middle")),
        [
            Event::Move { x: 10, y: 20 },
            key(0x11, true),
            key(0x10, true),
            button(true),
            button(false),
            key(0x10, false),
            key(0x11, false),
        ]
    );
    let triple = ClickKind {
        times: 3,
        ..ClickKind::LEFT
    };
    assert_eq!(click(triple).len(), 7, "there, and three times down and up");
}

#[test]
fn a_press_and_hold_waits_with_the_button_down_and_a_hover_only_goes_there() {
    let kind = ClickKind {
        hold_ms: 800,
        ..using("ctrl")
    };
    let home = Some((900, 700));
    let there = |kind| plan(&Action::Click { x: 1, y: 2, kind }, MIDDLE, home).unwrap();
    let plan = there(kind);
    assert_eq!(plan.gap, Duration::from_millis(800));
    assert_eq!(plan.batches.len(), 2);
    let down = |batch: &[Event]| batch.iter().filter(|e| e.release().is_some()).count();
    assert_eq!((down(&plan.batches[0]), down(&plan.batches[1])), (2, 0));
    assert_eq!(
        plan.batches[1].last(),
        Some(&Event::Move { x: 900, y: 700 })
    );
    let hover = there(ClickKind::HOVER);
    assert_eq!(hover.batches, [[Event::Move { x: 1, y: 2 }]], "and stays");
}

#[test]
fn held_keys_go_down_together_repeat_like_real_ones_and_come_up_again() {
    let key = |vk, down| Event::Key { vk, down };
    let plan = planned(Action::Key {
        combo: "shift+w".into(),
        hold_ms: 2000,
    });
    assert_eq!(plan.batches[0], [key(0x10, true), key(0x57, true)]);
    assert_eq!(
        plan.batches.last().unwrap()[..],
        [key(0x57, false), key(0x10, false)]
    );
    let took = plan.gap * (plan.batches.len() as u32 - 1);
    assert!(took.abs_diff(Duration::from_secs(2)) < Duration::from_millis(5));
    assert!(plan.batches[1].is_empty(), "not at once");
    let middle = &plan.batches[plan.batches.len() / 2];
    assert_eq!(middle[..], [key(0x57, true)], "only the last key repeats");
    // However short, it is still down and up.
    let short = planned(Action::Key {
        combo: "w".into(),
        hold_ms: 10,
    });
    assert_eq!(short.batches, [[key(0x57, true)], [key(0x57, false)]]);
    assert_eq!(short.gap, Duration::from_millis(10));
}

#[test]
fn a_drag_takes_the_button_and_the_keys_it_is_told() {
    let events = planned(Action::Drag {
        from: (0, 0),
        to: (9, 9),
        kind: using("shift+right"),
    })
    .batches
    .concat();
    let key = |down| Event::Key { vk: 0x10, down };
    let button = |down| Event::Button {
        button: Button::Right,
        down,
    };
    assert_eq!(events[1..3], [key(true), button(true)]);
    assert_eq!(events[events.len() - 2..], [button(false), key(false)]);
}

/// Stopped halfway, whatever was held is let go, each once.
#[test]
fn a_hold_that_is_stopped_leaves_nothing_down() {
    let hold = planned(Action::Key {
        combo: "shift+w+space".into(),
        hold_ms: 3000,
    });
    let click = planned(Action::Click {
        x: 1,
        y: 2,
        kind: ClickKind {
            hold_ms: 3000,
            ..using("ctrl+back")
        },
    });
    for (plan, most) in [(hold, 3), (click, 2)] {
        for stopped_after in 0..=plan.batches.len() {
            let mut up = Vec::new();
            for event in plan.batches[..stopped_after].concat() {
                track(&mut up, event);
            }
            let all = stopped_after == 0 || stopped_after == plan.batches.len();
            assert_eq!(up.len(), if all { 0 } else { most }, "{stopped_after}");
        }
    }
}
