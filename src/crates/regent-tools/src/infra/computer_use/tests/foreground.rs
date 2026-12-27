use super::super::ClickKind;
use super::*;

#[test]
fn input_is_refused_while_regent_is_in_front() {
    let typing = Action::Type { text: "hi".into() };
    assert!(refusal(&typing, Some("Regent")).is_some());
    assert!(refusal(&typing, Some("regent-app")).is_some());
    let scroll = Action::Scroll {
        at: None,
        across: false,
        notches: -5,
    };
    assert!(refusal(&scroll, Some("Regent")).is_some());
    let drag = Action::Drag {
        from: (1, 1),
        to: (2, 2),
        kind: ClickKind::LEFT,
    };
    assert!(refusal(&drag, Some("Regent")).is_some());
    let kind = ClickKind::LEFT;
    assert!(refusal(&Action::Click { x: 1, y: 1, kind }, Some("Regent")).is_some());
    assert!(
        refusal(
            &Action::Key {
                combo: "enter".into(),
                hold_ms: 0,
            },
            Some("REGENT")
        )
        .is_some()
    );
}

#[test]
fn other_apps_and_addressed_actions_are_allowed() {
    let typing = Action::Type { text: "hi".into() };
    assert!(refusal(&typing, Some("notepad")).is_none());
    assert!(refusal(&typing, None).is_none());
    assert!(refusal(&Action::FocusWindow { window_id: 7 }, Some("Regent")).is_none());
    assert!(refusal(&Action::Screenshot, Some("Regent")).is_none());
}

#[test]
fn an_instant_command_never_lands_in_regents_own_window() {
    let front = |name: &str| Some(name.to_owned());
    assert!(instant_in("scroll down", front("notepad")).is_some());
    assert!(instant_in("scroll down", front("Regent")).is_none());
    assert!(instant_in("scroll down", front("regent-desktop")).is_none());
    assert!(instant_in("scroll down", None).is_none());
    assert!(instant_in("click save", front("Regent")).is_none());
    // On a call Regent's window is often the one in front.
    assert!(instant_in("switch to Chrome", front("Regent")).is_some());
    assert!(instant_in("volume up", front("Regent")).is_some());
}

#[cfg(windows)]
#[test]
fn reading_the_foreground_process_never_panics() {
    if let Some(name) = process_name() {
        assert!(!name.is_empty());
    }
}
