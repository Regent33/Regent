//! Asking only before what cannot be undone (fake backend, eyes and window).
use super::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use crate::domain::irreversible::Focus;
use crate::domain::steps::Steps;
use crate::infra::computer_use::fakes::{FakeEyes, next_button};
use crate::infra::computer_use::foreground::Thing;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;
use async_trait::async_trait;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// Auto mode with "ask before what can't be undone" on. Writes down what it
/// is asked, and answers it with `yes`.
struct Careful {
    yes: bool,
    asked: Mutex<Vec<String>>,
}

#[async_trait]
impl ApprovalHandler for Careful {
    async fn request(&self, _: &str, action: &str, _: &str) -> ApprovalDecision {
        let action = format!("{action} (can be undone)");
        self.request_final("", &action, "").await
    }
    async fn request_final(&self, _: &str, action: &str, _: &str) -> ApprovalDecision {
        self.asked.lock().unwrap().push(action.to_owned());
        if self.yes {
            ApprovalDecision::Approve
        } else {
            ApprovalDecision::Deny
        }
    }
    fn asks_only_before_final(&self) -> bool {
        true
    }
}

fn careful(yes: bool) -> (Rig, Arc<Careful>) {
    careful_with(yes, FakeEyes::new())
}

fn careful_with(yes: bool, eyes: FakeEyes) -> (Rig, Arc<Careful>) {
    let mut rig = Rig::new(eyes);
    let user = Arc::new(Careful {
        yes,
        asked: Mutex::default(),
    });
    rig.user = user.clone();
    (rig, user)
}

fn button(name: &str) -> Option<Thing> {
    Some(Thing {
        name: name.into(),
        pressed: true,
    })
}

const CLICK: &str = r#"{"action": "click", "x": 5, "y": 5, "look": false}"#;

#[tokio::test]
async fn a_click_is_asked_about_by_the_name_of_what_is_there() {
    let _guard = human::TEST_INPUT.lock().await;
    for (name, asks) in [
        ("Send", true),
        ("Delete", true),
        ("Pay now", true),
        ("Open", false),
    ] {
        let (rig, user) = careful(false);
        *rig.desk.thing.lock().unwrap() = button(name);
        let out = rig.act(CLICK, &Steps::default()).await;
        assert_eq!(
            user.asked.lock().unwrap().len(),
            usize::from(asks),
            "{name}"
        );
        // A no is a no: nothing was clicked.
        assert_eq!(rig.sent().is_none(), asks, "{name}: {out}");
    }
    // A file or a tab with such a name is only opened.
    let (rig, _) = careful(false);
    *rig.desk.thing.lock().unwrap() = Some(Thing {
        name: "Send".into(),
        pressed: false,
    });
    assert_eq!(rig.act(CLICK, &Steps::default()).await["ok"], true);
}

#[tokio::test]
async fn scrolling_opening_and_plain_typing_never_ask() {
    let _guard = human::TEST_INPUT.lock().await;
    for args in [
        r#"{"action": "scroll", "direction": "down", "look": false}"#,
        r#"{"action": "type", "text": "hello", "look": false}"#,
        r#"{"action": "key", "keys": "pagedown", "look": false}"#,
        r#"{"action": "focus_window", "window_id": 7, "look": false}"#,
        r#"{"action": "right_click", "x": 5, "y": 5, "look": false}"#,
    ] {
        let (rig, user) = careful(false);
        *rig.desk.thing.lock().unwrap() = button("Delete");
        let out = rig.act(args, &Steps::default()).await;
        assert_eq!(out["ok"], true, "{args}: {out}");
        assert!(user.asked.lock().unwrap().is_empty(), "{args}");
    }
}

#[tokio::test]
async fn a_password_and_unsaved_work_are_asked_about() {
    let _guard = human::TEST_INPUT.lock().await;
    let (rig, user) = careful(false);
    *rig.desk.focus.lock().unwrap() = Some(Focus {
        password: true,
        ..Focus::default()
    });
    *rig.desk.title.lock().unwrap() = "*Untitled - Notepad".into();
    rig.act(
        r#"{"action": "type", "text": "hunter2"}"#,
        &Steps::default(),
    )
    .await;
    rig.act(
        r#"{"action": "close_window", "window_id": 7}"#,
        &Steps::default(),
    )
    .await;
    let asked = user.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains("password"), "{asked:?}");
    assert!(asked[1].contains("isn't saved"), "{asked:?}");
    // The card doesn't show the password itself.
    assert!(!asked[0].contains("hunter2"), "{asked:?}");
    assert!(rig.sent().is_none());
}

#[tokio::test]
async fn a_yes_goes_back_to_the_window_and_does_it_once() {
    let _guard = human::TEST_INPUT.lock().await;
    let (rig, user) = careful(true);
    *rig.desk.thing.lock().unwrap() = button("Send");
    assert_eq!(rig.act(CLICK, &Steps::default()).await["ok"], true);
    assert_eq!(user.asked.lock().unwrap().len(), 1);
    assert!(matches!(rig.sent(), Some(Action::Click { x: 5, y: 5, .. })));
    assert_eq!(rig.desk.window.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_target_is_judged_again_once_it_is_found() {
    let _guard = human::TEST_INPUT.lock().await;
    // The model says "Next"; the screen says it is Send.
    let args = r#"{"action": "click", "target": "Next", "look": false}"#;
    for (yes, clicked) in [(false, false), (true, true)] {
        let (rig, user) = careful_with(
            yes,
            FakeEyes {
                found: next_button(),
                ..FakeEyes::new()
            },
        );
        *rig.desk.thing.lock().unwrap() = button("Send");
        let out = rig.act(args, &Steps::default()).await;
        assert_eq!(user.asked.lock().unwrap().len(), 1, "{out}");
        assert_eq!(rig.sent().is_some(), clicked, "{out}");
    }
}

/// "Close this tab" names none: the window's title tells what is in it.
#[tokio::test]
async fn the_current_tab_with_unsaved_work_is_asked_about() {
    let _guard = human::TEST_INPUT.lock().await;
    let close = r#"{"action": "close_tab", "look": false}"#;
    for (title, asks) in [("*Letter - Notepad", 1), ("Letter - Notepad", 0)] {
        let (rig, user) = careful(false);
        *rig.desk.title.lock().unwrap() = title.into();
        let out = rig.act(close, &Steps::default()).await;
        assert_eq!(user.asked.lock().unwrap().len(), asks, "{title}: {out}");
        assert_eq!(rig.sent().is_none(), asks == 1, "{title}: {out}");
    }
}

/// The switch takes questions away only for the person at the computer.
#[tokio::test]
async fn a_turn_from_outside_is_still_asked_about_every_action() {
    let _guard = human::TEST_INPUT.lock().await;
    let (rig, user) = careful(false);
    let outside = rig.ctx().untrusted();
    for (name, undone) in [("Open", true), ("Send", false)] {
        *rig.desk.thing.lock().unwrap() = button(name);
        rig.run(CLICK, &outside).await;
        let asked = user.asked.lock().unwrap().pop().expect(name);
        assert_eq!(asked.contains("can be undone"), undone, "{asked}");
        assert!(rig.sent().is_none(), "{name}");
    }
}

/// Held with others, Enter still presses the button that has the keyboard.
/// Shift + Enter is a key of its own.
#[tokio::test]
async fn enter_among_held_keys_is_still_enter() {
    let _guard = human::TEST_INPUT.lock().await;
    for (keys, asks) in [
        ("w+enter", 1),
        ("shift+enter", 0),
        ("w+space", 1),
        ("w+a", 0),
    ] {
        let (rig, user) = careful(false);
        *rig.desk.focus.lock().unwrap() = Some(Focus {
            button: Some("Send".into()),
            ..Focus::default()
        });
        let hold =
            format!(r#"{{"action": "key", "keys": "{keys}", "hold_ms": 600, "look": false}}"#);
        rig.act(&hold, &Steps::default()).await;
        assert_eq!(user.asked.lock().unwrap().len(), asks, "{keys}");
        assert_eq!(rig.sent().is_none(), asks == 1, "{keys}");
    }
}
