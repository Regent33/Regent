use super::*;
use crate::domain::strokes::{lines, strokes};
use crate::infra::computer_use::contract::Button;

#[test]
fn each_stroke_is_drawn_with_the_button_down_and_nothing_between_them() {
    let two = strokes(&lines("M10 10C10 60 90 60 90 10M200 5L210 5").unwrap()).unwrap();
    let batches = trace(&two, &ClickKind::LEFT);
    let button = |down| Event::Button {
        button: Button::Left,
        down,
    };
    assert_eq!(batches[0], [Event::Move { x: 10, y: 10 }, button(true)]);
    let events = batches.concat();
    let at = |event: Event| events.iter().position(|e| *e == event).unwrap();
    // Up at the end of the first, and only then to where the second begins.
    assert_eq!(events[at(button(false)) - 1], Event::Move { x: 90, y: 10 });
    assert_eq!(events[at(button(false)) + 1], Event::Move { x: 200, y: 5 });
    assert_eq!(events.last(), Some(&button(false)));
    assert_eq!(events.iter().filter(|e| **e == button(true)).count(), 2);
}
