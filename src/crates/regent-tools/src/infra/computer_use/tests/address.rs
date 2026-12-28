//! A click said while pointing, and what goes to a window or to no window.
use crate::domain::levels::{Change, Dial};
use crate::domain::placing::Place;
use crate::domain::windows::Found;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::rig::Rig;
use crate::infra::computer_use::{Action, Button, human};

#[tokio::test]
async fn a_click_with_no_place_is_where_the_users_mouse_is() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let here = r#"{"action": "click", "keys": "middle", "sure": true, "look": false}"#;
    let out = rig.run(here, &rig.ctx()).await;
    assert!(out["error"].is_string() && rig.sent().is_none(), "{out}");
    *rig.desk.mouse.lock().unwrap() = Some((70, 80));
    rig.run(here, &rig.ctx()).await;
    let Some(Action::Click { x, y, kind }) = rig.sent() else {
        panic!("not clicked");
    };
    assert_eq!((x, y, kind.button), (70, 80, Button::Middle));
    // Where their mouse is tells nothing about what a model means.
    let models = r#"{"action": "click", "keys": "middle", "look": false}"#;
    let out = rig.run(models, &rig.ctx()).await;
    assert!(out["error"].as_str().unwrap().contains("x and y"), "{out}");
    assert_eq!(rig.sent(), None);
}

#[tokio::test]
async fn a_window_is_placed_by_its_name_or_as_the_one_in_front() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    *rig.desk.open.lock().unwrap() = vec![("mail", Found::window(7))];
    let to = Place::named("left half").unwrap();
    for (name, window_id) in [("", 1), (r#""name": "mail","#, 7)] {
        let args = format!(
            r#"{{"action": "place", {name} "direction": "left half", "sure": true, "look": false}}"#
        );
        let out = rig.run(&args, &rig.ctx()).await;
        assert_eq!(rig.sent(), Some(Action::Place { window_id, to }));
        assert_eq!(out["said"], "done", "the tool tells where it is: {out}");
    }
}

#[tokio::test]
async fn the_volume_can_be_set_with_regents_own_window_in_front() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let args = r#"{"action": "volume", "amount": 40, "sure": true, "look": false}"#;
    let out = rig.run(args, &rig.ctx()).await;
    let (dial, change) = (Dial::Volume, Change::To(40));
    assert_eq!(rig.sent(), Some(Action::Level { dial, change }));
    assert_eq!(out["said"], "done");
}

#[tokio::test]
async fn a_shortcut_that_closes_is_refused_however_it_is_held() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    for keys in ["rctrl+w", "ctrl+shift+w", "lalt+f4"] {
        let args = format!(r#"{{"action": "key", "keys": "{keys}", "hold_ms": 700}}"#);
        let out = rig.run(&args, &rig.ctx()).await;
        assert!(out["error"].as_str().unwrap().contains("blocked"), "{out}");
        assert_eq!(rig.sent(), None);
    }
}
