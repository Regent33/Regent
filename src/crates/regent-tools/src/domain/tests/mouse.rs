use super::*;

fn using(words: &str) -> ClickKind {
    ClickKind::LEFT.using(words).unwrap()
}

#[test]
fn a_click_takes_any_button_and_any_keys_held() {
    assert_eq!(using(""), ClickKind::LEFT);
    assert_eq!(using("Right"), ClickKind::RIGHT);
    let kind = using("ctrl + Shift+middle");
    assert_eq!(kind.button, Button::Middle);
    assert_eq!(kind.keys().collect::<Vec<_>>(), [CTRL, SHIFT]);
    assert_eq!(kind.label(), "ctrl+shift+middle-click");
    assert_eq!(using("back").button, Button::Back);
    assert_eq!(using("x2").button, Button::Forward);
    let all = using("ctrl+alt+shift+win+ctrl");
    assert_eq!(all.keys().count(), 4, "each once");
}

#[test]
fn a_wrong_word_is_a_clear_error_and_never_another_click() {
    for wrong in ["w", "ctrl+w", "top", "ctrl+s+right"] {
        let why = ClickKind::LEFT.using(wrong).unwrap_err();
        assert!(why.contains("no mouse button"), "{wrong}: {why}");
    }
}

#[test]
fn the_card_says_what_it_will_do() {
    let times = |times| ClickKind {
        times,
        ..ClickKind::LEFT
    };
    assert_eq!(times(1).label(), "click");
    assert_eq!(times(2).label(), "double-click");
    assert_eq!(times(3).label(), "triple-click");
    assert_eq!(ClickKind::HOVER.label(), "move the mouse to");
    let held = ClickKind {
        hold_ms: 800,
        ..using("shift")
    };
    assert_eq!(held.label(), "shift+click and hold for 800 ms");
}
