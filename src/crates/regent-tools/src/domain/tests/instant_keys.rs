use crate::domain::instant::{instant_anywhere, instant_command};

fn args(heard: &str, front: &str) -> Option<(String, String)> {
    let args = instant_command(heard, front)?.args;
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_owned();
    Some((text("action"), text("text") + &text("keys")))
}

#[test]
fn text_is_typed_as_it_was_said() {
    for (heard, typed) in [
        ("Type hello world.", "hello world"),
        (
            "Regent, can you type Good Morning, Ana!",
            "Good Morning, Ana!",
        ),
        ("type 42", "42"),
        ("Type cats and dogs", "cats and dogs"),
        ("Type cats, and press enter.", "cats\n"),
        ("type “the end”", "the end"),
        ("Type \"please\"", "please"),
    ] {
        let wanted = Some(("type".to_owned(), typed.to_owned()));
        assert_eq!(args(heard, "notepad"), wanted, "{heard}");
    }
}

#[test]
fn a_piece_of_writing_is_the_models() {
    for heard in [
        "Type",
        "Type a letter to Ana",
        "Type my address",
        "Type that again",
        "Type out the whole poem",
        "Type hello in the search box",
        "Type hello and click send",
        "Type an email saying I'm late",
        "Type hello please",
        "Type one two three four five six seven eight nine ten eleven twelve thirteen",
        "What type of dog is this?",
        "Type ls",
    ] {
        // A command line runs what it is given.
        let front = if heard.ends_with("ls") {
            "powershell"
        } else {
            "notepad"
        };
        let typed = args(heard, front).filter(|(action, _)| action == "type");
        assert_eq!(typed, None, "{heard}");
    }
}

#[test]
fn keys_people_name_are_pressed() {
    for (heard, keys) in [
        ("Press Enter.", "enter"),
        ("hit escape", "esc"),
        ("press the delete key", "delete"),
        ("press the down arrow", "down"),
        ("press F5", "f5"),
        ("copy", "ctrl+c"),
        ("Paste it here", "ctrl+v"),
        ("Select all", "ctrl+a"),
        ("save the file", "ctrl+s"),
        ("next song", "medianext"),
        ("show the desktop", "win+d"),
    ] {
        let wanted = Some(("key".to_owned(), keys.to_owned()));
        assert_eq!(args(heard, "notepad"), wanted, "{heard}");
    }
    // The browser would ask where to save its page.
    assert_eq!(args("save the file", "chrome"), None);
    // In a command line these stop programs or run them.
    for heard in ["copy", "press enter", "paste"] {
        assert_eq!(args(heard, "windowsterminal"), None, "{heard}");
    }
}

#[test]
fn the_volume_is_nobodys_window() {
    assert!(instant_anywhere("volume up").is_some());
    assert!(instant_anywhere("copy").is_none());
    assert!(instant_command("copy this", "notepad").unwrap().unclear);
}
