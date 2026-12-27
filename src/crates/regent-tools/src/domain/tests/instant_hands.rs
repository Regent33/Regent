use crate::domain::instant::{instant_anywhere, instant_command};
use serde_json::{Value, json};

/// The action it is, without what every one of these has.
fn done(heard: &str, front: &str) -> Option<Value> {
    let mut args = instant_command(heard, front)?.args;
    assert_eq!(args["sure"], true, "{heard}: never a guess");
    let left = args.as_object_mut().unwrap();
    left.remove("sure");
    left.remove("look");
    Some(args)
}

#[test]
fn every_click_can_be_said() {
    for (heard, wanted) in [
        ("Middle click", json!({"keys": "middle"})),
        ("click here", json!({})),
        ("Right-click", json!({"keys": "right"})),
        ("double click there", json!({"amount": 2})),
        (
            "Ctrl click Report",
            json!({"keys": "ctrl", "target": "report"}),
        ),
        (
            "control-click on the Report",
            json!({"keys": "control", "target": "report"}),
        ),
        (
            "ctrl+shift click Row 3",
            json!({"keys": "ctrl+shift", "target": "row 3"}),
        ),
        (
            "Shift and alt middle click the Title",
            json!({"keys": "shift+alt+middle", "target": "title"}),
        ),
        (
            "Triple-click the first line",
            json!({"amount": 3, "target": "first line"}),
        ),
        (
            "Press and hold Record for two seconds",
            json!({"target": "record", "hold_ms": 2000}),
        ),
    ] {
        let mut wanted = wanted;
        wanted["action"] = json!("click");
        assert_eq!(done(heard, "notepad"), Some(wanted), "{heard}");
    }
}

#[test]
fn keys_are_held_and_pressed_together() {
    for (heard, keys, ms) in [
        ("Hold W for two seconds.", "w", Some(2000)),
        ("hold down the W key for half a second", "w", Some(500)),
        ("Hold shift and W for 1.5 seconds", "shift+w", Some(1500)),
        ("hold the space bar for a second", "space", Some(1000)),
        ("hold the up arrow for three seconds", "up", Some(3000)),
        ("press and hold D for one second", "d", Some(1000)),
        ("Press ctrl shift T", "ctrl+shift+t", None),
        ("press W and space together", "w+space", None),
        ("press ctrl+s", "ctrl+s", None),
        ("press windows R", "windows+r", None),
    ] {
        let mut wanted = json!({"action": "key", "keys": keys});
        if let Some(ms) = ms {
            wanted["hold_ms"] = json!(ms);
        }
        assert_eq!(done(heard, "game"), Some(wanted), "{heard}");
    }
    // A command line runs what it is given.
    assert_eq!(done("hold W for two seconds", "powershell"), None);
}

#[test]
fn the_sound_and_the_light_go_to_a_level_whatever_is_in_front() {
    let level = |dial: &str, way: Option<&str>, amount: Option<i64>| {
        let mut args = json!({"action": dial});
        if let Some(way) = way {
            args["direction"] = json!(way);
        }
        if let Some(amount) = amount {
            args["amount"] = json!(amount);
        }
        Some(args)
    };
    for (heard, wanted) in [
        ("Volume to 40", level("volume", None, Some(40))),
        (
            "Set the volume to forty five percent",
            level("volume", None, Some(45)),
        ),
        ("volume 40%", level("volume", None, Some(40))),
        ("volume up", level("volume", Some("up"), None)),
        (
            "Turn the volume down, please",
            level("volume", Some("down"), None),
        ),
        ("turn up the volume", level("volume", Some("up"), None)),
        (
            "turn the volume down by 20",
            level("volume", Some("down"), Some(20)),
        ),
        ("turn the volume up to 60", level("volume", None, Some(60))),
        ("volume to half", level("volume", None, Some(50))),
        ("Mute", level("volume", Some("mute"), None)),
        ("unmute the sound", level("volume", Some("unmute"), None)),
        ("What's the volume?", level("volume", None, None)),
        ("Brighter", level("brightness", Some("up"), None)),
        ("dim the screen", level("brightness", Some("down"), None)),
        ("Brightness 60", level("brightness", None, Some(60))),
        (
            "turn down the brightness",
            level("brightness", Some("down"), None),
        ),
    ] {
        for front in ["chrome", "powershell"] {
            assert_eq!(done(heard, front), wanted, "{heard}");
        }
        assert!(instant_anywhere(heard).is_some(), "{heard}");
    }
    assert!(instant_command("brighter", "chrome").unwrap().unclear);
}

#[test]
fn a_window_goes_where_it_is_told() {
    for (heard, wanted) in [
        (
            "Move this window to the left half",
            json!({"direction": "left half"}),
        ),
        (
            "put the window in the top right corner",
            json!({"direction": "top right corner"}),
        ),
        ("snap this window right", json!({"direction": "right"})),
        ("Next monitor", json!({"direction": "next monitor"})),
        (
            "move this window to the other screen",
            json!({"direction": "other screen"}),
        ),
        ("Make it smaller", json!({"direction": "smaller"})),
        ("make this window bigger", json!({"direction": "bigger"})),
        (
            "Move Chrome to the left half",
            json!({"direction": "left half", "name": "chrome"}),
        ),
    ] {
        let mut wanted = wanted;
        wanted["action"] = json!("place");
        assert_eq!(done(heard, "powershell"), Some(wanted), "{heard}");
    }
    let unclear = |heard: &str| instant_command(heard, "word").unwrap().unclear;
    assert!(unclear("make it smaller") && !unclear("make this window smaller"));
}

#[test]
fn ordinary_talk_is_still_the_models() {
    for heard in [
        "hold on for two seconds",
        "Hold W",
        "hold W for two minutes",
        "hold W for ninety seconds",
        "volume to 140",
        "What is the volume of a cylinder?",
        "move the meeting to Monday",
        "make it shorter",
        "make the title bigger",
        "put it in the report",
        "turn it off",
        "press W and see what happens together",
    ] {
        let acts = instant_command(heard, "notepad")
            .filter(|c| c.args["action"] != "click" || c.args["target"].is_null());
        assert_eq!(acts, None, "{heard}");
    }
}
