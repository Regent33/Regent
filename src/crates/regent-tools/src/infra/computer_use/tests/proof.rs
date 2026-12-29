//! A few words done without a model, and a last action that carries the
//! model's answer: found for certain, done, and checked by the computer.
use crate::domain::irreversible::Focus;
use crate::domain::reading::Word;
use crate::domain::steps::Steps;
use crate::domain::windows::Found;
use crate::infra::computer_use::fakes::{FakeEyes, button};
use crate::infra::computer_use::rig::Rig;
use crate::infra::computer_use::{Action, ClickKind, human};
use std::sync::atomic::Ordering;

const SAVE: &str = r#"{"action": "click", "target": "Save", "sure": true, "look": false}"#;

/// A screen that repaints now and then for `busy_ms`.
fn eyes(busy_ms: u64) -> FakeEyes {
    FakeEyes {
        one: button("Save"),
        busy_ms,
        ..FakeEyes::new()
    }
}

#[tokio::test]
async fn a_button_named_once_is_clicked_without_a_picture() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(eyes(600));
    let out = rig.run(SAVE, &rig.ctx()).await;
    let kind = ClickKind::LEFT;
    assert_eq!(
        rig.sent(),
        Some(Action::Click {
            x: 400,
            y: 320,
            kind
        })
    );
    assert_eq!(rig.reads(), 0);
    assert!(out["error"].is_null() && out["said"].is_null(), "{out}");
}

#[tokio::test]
async fn what_is_not_certain_is_not_clicked_and_no_model_is_asked_for_it() {
    let _guard = human::TEST_INPUT.lock().await;
    // The picture model could guess, and UI Automation found two of them.
    let rig = Rig::new(FakeEyes {
        one: None,
        found: super::super::fakes::next_button(),
        grounds: Ok("[POINT:800,500:Save]".into()),
        ..eyes(0)
    });
    let out = rig.run(SAVE, &rig.ctx()).await;
    assert!(out["error"].as_str().unwrap().contains("certain"), "{out}");
    assert_eq!(rig.sent(), None);
}

#[tokio::test]
async fn a_greyed_out_button_is_said_to_be_one() {
    let _guard = human::TEST_INPUT.lock().await;
    let mut one = button("Save").unwrap();
    one.enabled = false;
    let rig = Rig::new(FakeEyes {
        one: Some(one),
        ..eyes(0)
    });
    // With and without a model.
    for args in [SAVE, r#"{"action": "click", "target": "Save"}"#] {
        let out = rig.run(args, &rig.ctx()).await;
        assert!(
            out["error"].as_str().unwrap().contains("greyed out"),
            "{out}"
        );
        assert_eq!(rig.sent(), None);
    }
}

#[tokio::test]
async fn words_are_typed_only_into_a_text_box_that_is_no_password() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(eyes(600));
    let typing = r#"{"action": "type", "text": "hello", "sure": true, "look": false}"#;
    let focus = |text, password| Focus {
        text,
        password,
        ..Focus::default()
    };
    for (at, typed) in [
        (None, false),
        (Some(focus(false, false)), false),
        (Some(focus(true, true)), false),
        (Some(focus(true, false)), true),
    ] {
        *rig.desk.focus.lock().unwrap() = at.clone();
        let out = rig.run(typing, &rig.ctx()).await;
        assert_eq!(rig.sent().is_some(), typed, "{at:?}: {out}");
        assert_eq!(out["error"].is_null(), typed, "{at:?}: {out}");
    }
}

#[tokio::test]
async fn it_owns_up_when_nothing_moved() {
    let _guard = human::TEST_INPUT.lock().await;
    let scroll = r#"{"action": "scroll", "sure": true, "look": false}"#;
    for own_cursor in [false, true] {
        let rig = Rig::new(FakeEyes {
            own_cursor,
            ..eyes(0)
        });
        let out = rig.run(scroll, &rig.ctx()).await;
        let said = out["said"].as_str();
        assert!(said.is_some_and(|s| s.contains("Nothing moved")), "{out}");
    }
    // A click may close the window, and then none is in front for a moment.
    for blind in [0..0, 1..4] {
        let rig = Rig::new(FakeEyes { blind, ..eyes(600) });
        let out = rig.run(scroll, &rig.ctx()).await;
        assert!(out["said"].is_null(), "{out}");
    }
}

const SAYS: &str = r#"{"action": "click", "x": 5, "y": 5, "say": "Clicked it."}"#;

#[tokio::test]
async fn an_answer_sent_with_the_last_action_stands_once_that_worked() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(eyes(600));
    let out = rig.act(SAYS, &Steps::default()).await;
    assert_eq!(out["done"], true, "{out}");
    assert_eq!(rig.reads(), 0, "nothing more to look at");
    // Nothing changed: the model has to see that before it says anything.
    let rig = Rig::new(eyes(0));
    let out = rig.act(SAYS, &Steps::default()).await;
    assert!(out["done"].is_null(), "{out}");
    assert_eq!(rig.reads(), 1);
}

#[tokio::test]
async fn an_answer_does_not_stand_when_something_came_up() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(eyes(600));
    let desk = rig.desk.clone();
    let dialog = tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        desk.window.store(2, Ordering::SeqCst);
    });
    let out = rig.act(SAYS, &Steps::default()).await;
    dialog.await.unwrap();
    assert!(out["done"].is_null(), "{out}");
    assert_eq!(rig.reads(), 1, "the model sees what came up");
}

#[tokio::test]
async fn a_window_is_named_or_it_is_the_one_in_front() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(eyes(0));
    let page = Found { id: 8, page: true };
    *rig.desk.open.lock().unwrap() = vec![("mail", Found::window(7)), ("news", page)];
    let look = |action: &str| format!(r#"{{"action": {action}, "look": false}}"#);
    rig.run(&look(r#""focus_window", "name": "mail""#), &rig.ctx())
        .await;
    assert_eq!(rig.sent(), Some(Action::FocusWindow { window_id: 7 }));
    rig.run(&look(r#""close_tab""#), &rig.ctx()).await;
    let target = String::new();
    assert_eq!(
        rig.sent(),
        Some(Action::CloseTab {
            window_id: 1,
            target
        })
    );
    rig.run(&look(r#""maximize""#), &rig.ctx()).await;
    assert_eq!(
        rig.sent(),
        Some(Action::Resize {
            window_id: 1,
            large: true
        })
    );
    // A page is closed by its tab. A tab's title given as the name will do.
    for (said, window_id, target) in [
        (r#""close_window", "name": "news""#, 8, "news"),
        (r#""close_tab", "name": "news""#, 8, ""),
        (r#""close_tab", "name": "weather""#, 1, "weather"),
    ] {
        rig.run(&look(said), &rig.ctx()).await;
        let target = target.to_owned();
        assert_eq!(rig.sent(), Some(Action::CloseTab { window_id, target }));
    }
    rig.run(&look(r#""select_tab", "name": "news""#), &rig.ctx())
        .await;
    let target = "news".to_owned();
    let news = Action::SelectTab {
        window_id: 8,
        target,
    };
    assert_eq!(rig.sent(), Some(news));
    for unknown in [r#""focus_window", "name": "chess""#, r#""focus_window""#] {
        let out = rig.run(&look(unknown), &rig.ctx()).await;
        assert!(out["error"].is_string(), "{out}");
        assert_eq!(rig.sent(), None);
    }
}

/// After an action the window's own text is enough, unless it has none or the
/// model asked something.
#[tokio::test]
async fn what_an_action_left_is_read_by_this_computer_not_by_a_picture_model() {
    let _guard = human::TEST_INPUT.lock().await;
    let word = |(i, text): (usize, &str)| Word {
        text: text.into(),
        rect: button("x").unwrap().rect,
        line: i / 3,
        front: true,
    };
    let words = |text: &str| text.split(' ').enumerate().map(word).collect();
    let click = r#"{"action": "click", "x": 5, "y": 5}"#;
    let asks = r#"{"action": "click", "x": 5, "y": 5, "question": "Is it blue?"}"#;
    for (text, args, reads) in [
        ("Save changes to Letter? Yes No", click, 0),
        ("Untitled", click, 1),
        ("Save changes to Letter? Yes No", asks, 1),
    ] {
        let rig = Rig::new(FakeEyes {
            words: words(text),
            ..eyes(0)
        });
        let out = rig.act(args, &Steps::default()).await;
        assert_eq!(rig.reads(), reads, "{text}: {out}");
        let seen = out["vision"]["analysis"].as_str().unwrap();
        let local = seen.contains("form") && seen.contains("Save changes to\nLetter? Yes No");
        assert_eq!(local, reads == 0, "{seen}");
    }
}
