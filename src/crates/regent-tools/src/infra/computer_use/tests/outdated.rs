//! A click on what was there at the last look (fake backend, eyes, window).

use crate::domain::steps::Steps;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::foreground::Thing;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;
use std::sync::atomic::Ordering;

const FOLDER: &str = r#"{"action": "click", "target": "Folder", "x": 55, "y": 107}"#;

fn rig() -> Rig {
    let rig = Rig::new(FakeEyes::new());
    *rig.desk.thing.lock().unwrap() = Some(Thing {
        name: "Home".into(),
        pressed: false,
    });
    rig
}

#[tokio::test]
async fn what_the_last_look_named_and_is_gone_is_not_clicked_by_its_place() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = rig();
    let ctx = rig.ctx().with_steps(Steps::default());
    ctx.outside()
        .names(["New", "Folder"].map(String::from).into());
    let out = rig.run(FOLDER, &ctx).await;
    let why = out["not_done"].as_str().unwrap_or_default();
    assert!(why.contains("Folder") && why.contains("Home"), "{out}");
    assert_eq!(rig.sent(), None);
    assert_eq!(out["vision"]["analysis"], "the Next page", "a fresh look");
}

/// "The blue arrow" is no name: what is at the place is what was seen.
#[tokio::test]
async fn a_description_or_the_thing_itself_is_clicked() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = rig();
    let ctx = rig.ctx().with_steps(Steps::default());
    ctx.outside().names(vec!["Folder".into(), "Home".into()]);
    for target in ["the blue arrow", "Home"] {
        let args = FOLDER.replace("Folder", target);
        assert_eq!(rig.run(&args, &ctx).await["ok"], true);
        assert!(rig.sent().is_some(), "{target}");
    }
}

#[tokio::test]
async fn an_open_menu_is_not_clicked_shut_before_the_next_step() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = rig();
    rig.desk.open_there.store(true, Ordering::SeqCst);
    let args = FOLDER.replace("Folder", "Home");
    for more in [true, false] {
        let out = rig.act(&args, &Steps::default().then(more)).await;
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(rig.sent().is_none(), more, "alone, it may be to shut it");
    }
}
