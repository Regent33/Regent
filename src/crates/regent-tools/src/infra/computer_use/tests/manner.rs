//! Practice mode with a fake computer: everything is shown, nothing arrives.
use super::fakes::{FakeEyes, next_button};
use super::manner::PointerSpeed;
use super::rig::Rig;
use crate::domain::contracts::DenyAll;
use crate::domain::steps::Steps;
use std::sync::Arc;

#[tokio::test(start_paused = true)]
async fn in_practice_nothing_reaches_the_computer_and_nothing_is_asked() {
    let mut rig = Rig::new(FakeEyes {
        found: next_button(),
        ..FakeEyes::new()
    });
    rig.practise();
    // Anything asked about would be refused.
    rig.user = Arc::new(DenyAll);
    for args in [
        r#"{"action": "click", "x": 5, "y": 5}"#,
        r#"{"action": "click", "target": "the Next button", "name": "Next"}"#,
        r#"{"action": "type", "text": "hello"}"#,
        r#"{"action": "key", "keys": "ctrl+s"}"#,
        r#"{"action": "close_window", "window_id": 7}"#,
        r#"{"action": "open", "name": "Notepad"}"#,
    ] {
        let out = rig.act(args, &Steps::default()).await;
        assert_eq!(out["ok"], true, "{args}: {out}");
        let said = out["practice"].as_str().unwrap_or_default();
        assert!(said.contains("nothing was touched"), "{args}: {out}");
        assert!(rig.sent().is_none(), "{args} reached the computer");
    }
    assert_eq!(
        rig.reads(),
        0,
        "nothing changed, so there is nothing to see"
    );
    // Looking is not touching: it goes to the screen as always.
    let out = rig
        .act(r#"{"action": "screenshot"}"#, &Steps::default())
        .await;
    assert!(out.get("practice").is_none(), "{out}");
    assert_eq!(rig.reads(), 1);
}

#[test]
fn the_speeds_are_written_the_way_the_app_and_the_cli_write_them() {
    let speed = |word: &str| serde_json::from_str::<PointerSpeed>(word);
    assert_eq!(speed("\"slow\"").unwrap(), PointerSpeed::Slow);
    assert_eq!(speed("\"normal\"").unwrap(), PointerSpeed::default());
    assert!(speed("\"warp\"").is_err());
}
