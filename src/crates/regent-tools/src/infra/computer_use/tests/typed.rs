use crate::domain::pointing::Rect;
use crate::domain::steps::Steps;
use crate::infra::computer_use::Action;
use crate::infra::computer_use::fakes::FakeEyes;
use crate::infra::computer_use::human;
use crate::infra::computer_use::rig::Rig;

const TYPE: &str = r#"{"action": "type", "text": "Hello there"}"#;

#[tokio::test]
async fn letters_that_never_arrived_are_told() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    for (reads, wrong) in [
        (Some("Dear Ana, Hello there"), false),
        (Some("Dear Ana, Helo thre"), true),
        // A canvas, a game, a password: nobody can read it back.
        (None, false),
    ] {
        *rig.desk.written.lock().unwrap() = reads.map(str::to_owned);
        let out = rig.act(TYPE, &Steps::default()).await;
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(out["box_reads"].is_string(), wrong, "{out}");
        assert_eq!(out["typed_differs"].is_string(), wrong, "{out}");
    }
    // "I've added it", said of words that are not there.
    *rig.desk.written.lock().unwrap() = Some("Dear Ana,".into());
    let said = r#"{"action": "type", "text": "Hello there", "say": "I added it."}"#;
    let out = rig.act(said, &Steps::default()).await;
    assert!(
        out["done"].is_null() && out["box_reads"].is_string(),
        "{out}"
    );
}

#[tokio::test]
async fn words_are_replaced_only_where_they_are() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    *rig.desk.written.lock().unwrap() = Some("Lunch on Friday, then Saturday".into());
    let swap = |from: &str, to: &str| {
        format!(r#"{{"action": "type", "replace": "{from}", "text": "{to}", "look": false}}"#)
    };
    let out = rig
        .act(&swap("Monday", "Saturday"), &Steps::default())
        .await;
    assert!(out["error"].as_str().unwrap().contains("Monday"), "{out}");
    assert_eq!(rig.sent(), None, "nothing was typed over anything else");

    let out = rig
        .act(&swap("Friday", "Saturday"), &Steps::default())
        .await;
    assert_eq!(out["action"], r#"replace "Friday": type "Saturday""#);
    assert!(matches!(rig.sent(), Some(Action::Type { text, .. }) if text == "Saturday"));
    // Nothing in its place: it goes.
    let out = rig.act(&swap("Friday", ""), &Steps::default()).await;
    assert_eq!(out["ok"], true, "{out}");
    assert!(matches!(rig.sent(), Some(Action::Key { combo, .. }) if combo == "delete"));
}

#[tokio::test]
async fn words_in_another_box_than_the_one_clicked_are_told() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let to = Rect {
        x: 100,
        y: 100,
        width: 400,
        height: 30,
    };
    *rig.desk.keyboard.lock().unwrap() = Some(("To".into(), to));
    let steps = Steps::default();
    let click = |y: i32| format!(r#"{{"action": "click", "x": 200, "y": {y}, "look": false}}"#);
    // Into the box that was clicked, and where a key went on to.
    rig.act(&click(110), &steps).await;
    let out = rig.act(TYPE, &steps).await;
    assert!(out["typed_elsewhere"].is_null(), "{out}");
    rig.act(&click(300), &steps).await;
    rig.act(r#"{"action": "key", "keys": "tab"}"#, &steps).await;
    let out = rig.act(TYPE, &steps).await;
    assert!(out["typed_elsewhere"].is_null(), "{out}");
    // The message was clicked, and To still had the keyboard.
    rig.act(&click(300), &steps).await;
    rig.act(r#"{"action": "key", "keys": "ctrl+a"}"#, &steps)
        .await;
    let out = rig.act(TYPE, &steps).await;
    let told = out["typed_elsewhere"].as_str().unwrap();
    assert!(told.contains("Hello there") && told.contains("To"), "{out}");
    assert!(out["done"].is_null(), "never taken as done: {out}");
    // It stays told until the answer is over.
    let out = rig.act(&click(110), &steps).await;
    assert!(out["typed_elsewhere"].is_string(), "{out}");
}

#[tokio::test]
async fn markdown_arrives_with_its_formatting_and_is_read_back_without_its_marks() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    *rig.desk.written.lock().unwrap() = Some("on Thursday\n• the photos".into());
    let call = r#"{"action": "type", "rich": true, "text": "on **Thursday**\n- the photos"}"#;
    let out = rig.act(call, &Steps::default()).await;
    assert!(out["typed_differs"].is_null(), "{out}");
    let Some(Action::Type { text, html }) = rig.sent() else {
        panic!("{out}");
    };
    assert_eq!(text, "on Thursday\n- the photos");
    assert_eq!(
        html.as_deref(),
        Some("<p>on <b>Thursday</b></p><ul><li>the photos</li></ul>")
    );
}

#[tokio::test]
async fn a_list_that_typing_opened_is_chosen_from_before_anything_else() {
    let _guard = human::TEST_INPUT.lock().await;
    let rig = Rig::new(FakeEyes::new());
    let steps = Steps::default();
    let offer = |names: &[&str]| {
        let names = names.iter().map(|n| (*n).to_owned()).collect();
        *rig.desk.offers.lock().unwrap() = Some(names);
    };
    const CLICK: &str = r#"{"action": "click", "x": 5, "y": 5}"#;
    offer(&["Manila, Philippines", "Manila, Utah"]);
    rig.act(TYPE, &steps.then(true)).await;
    rig.sent();
    let out = rig.act(CLICK, &steps).await;
    let why = out["not_done"].as_str().unwrap();
    assert!(why.contains("Manila, Utah"), "{out}");
    assert_eq!(rig.sent(), None, "nothing went to the list");
    // A key is an answer to the list, and one that is empty is none.
    let down = r#"{"action": "key", "keys": "down"}"#;
    assert_eq!(rig.act(down, &steps).await["ok"], true);
    rig.act(TYPE, &steps.then(true)).await;
    offer(&[]);
    assert_eq!(rig.act(CLICK, &steps).await["ok"], true);
    // A whole address has nothing to choose.
    offer(&["ben@example.com Ben Cruz"]);
    let whole = r#"{"action": "type", "text": "ben@example.com"}"#;
    rig.act(whole, &steps.then(true)).await;
    assert_eq!(rig.act(CLICK, &steps).await["ok"], true);
    // The only contact of that name is taken, and the click goes on.
    offer(&["hello@example.com Hello there"]);
    rig.act(TYPE, &steps.then(true)).await;
    let desk = std::sync::Arc::clone(&rig.desk);
    let taken = tokio::spawn(async move {
        // Not at once, as in a browser.
        tokio::time::sleep(std::time::Duration::from_millis(180)).await;
        *desk.offers.lock().unwrap() = Some(Vec::new());
    });
    assert_eq!(rig.act(CLICK, &steps).await["ok"], true);
    taken.await.unwrap();
    let all = rig.backend.all.lock().unwrap();
    let keys: Vec<_> = all
        .iter()
        .rev()
        .skip(1)
        .take(3)
        .map(Action::label)
        .collect();
    assert_eq!(keys, ["press enter", "press enter", "press down"]);
}
