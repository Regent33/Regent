use crate::domain::instant::{instant_anywhere, instant_command};
use serde_json::{Value, json};

/// The action it is, without what every one of these has.
fn done(heard: &str, front: &str) -> Option<Value> {
    let mut args = instant_command(heard, front)?.args;
    assert_eq!(args["sure"], true, "{heard}: never a guess");
    let args_left = args.as_object_mut().unwrap();
    args_left.remove("sure");
    args_left.remove("look");
    Some(args)
}

#[test]
fn a_thing_that_is_named_is_clicked_or_shown() {
    let to = |action: &str, target: &str| Some(json!({"action": action, "target": target}));
    let show = |target: &str, short: bool| {
        Some(json!({"action": "show", "target": target, "short": short}))
    };
    for (heard, wanted) in [
        ("Click Save.", to("click", "save")),
        (
            "Click on the Save button, please",
            to("click", "save button"),
        ),
        ("Regent, press Sign In", to("click", "sign in")),
        ("tap Next", to("click", "next")),
        ("hit submit", to("click", "submit")),
        ("Double-click Row 3", to("double_click", "row 3")),
        ("double click on row 3", to("double_click", "row 3")),
        (
            "Right-click the Desktop icon",
            to("right_click", "desktop icon"),
        ),
        ("Where is the Export button?", show("export button", false)),
        ("Where's settings?", show("settings", true)),
        ("Point to the Layout tab", show("layout tab", false)),
    ] {
        assert_eq!(done(heard, "notepad"), wanted, "{heard}");
    }
}

#[test]
fn a_window_or_a_tab_is_named_or_is_the_one_in_front() {
    for (heard, wanted) in [
        (
            "Switch to Chrome",
            json!({"action": "focus_window", "name": "chrome"}),
        ),
        (
            "go to the Excel window",
            json!({"action": "focus_window", "name": "excel"}),
        ),
        ("Close this tab", json!({"action": "close_tab"})),
        ("close that tab.", json!({"action": "close_tab"})),
        ("Close the tab", json!({"action": "close_tab"})),
        (
            "Switch to the Gmail tab",
            json!({"action": "select_tab", "target": "gmail"}),
        ),
        (
            "close the Gmail tab",
            json!({"action": "close_tab", "target": "gmail"}),
        ),
        ("Close the window", json!({"action": "close_window"})),
        (
            "Close Notepad",
            json!({"action": "close_window", "name": "notepad"}),
        ),
        ("Maximize this window", json!({"action": "maximize"})),
        ("minimise", json!({"action": "minimize"})),
    ] {
        // Whatever is in front, a terminal too.
        for front in ["chrome", "powershell"] {
            assert_eq!(done(heard, front).as_ref(), Some(&wanted), "{heard}");
        }
        assert!(instant_anywhere(heard).is_some(), "{heard}");
    }
}

#[test]
fn a_place_in_a_page_or_a_talk_is_no_window() {
    for heard in [
        "go to page five",
        "Go to the next tab",
        "go to the first tab",
        "Go back to what you said",
        "Go back to the beginning",
        "go to sleep",
        "close everything",
        "close your eyes and count to ten",
        "Switch to a warmer tone in the last paragraph",
    ] {
        assert!(instant_anywhere(heard).is_none(), "{heard}");
    }
}
