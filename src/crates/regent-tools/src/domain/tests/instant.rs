use super::*;
use serde_json::json;

fn args(heard: &str, front: &str) -> Option<serde_json::Value> {
    instant_command(heard, front).map(|c| c.args)
}

#[test]
fn everyday_words_become_one_action() {
    let scroll = |direction: &str, amount: i32| json!({"action": "scroll", "direction": direction, "amount": amount, "sure": true, "look": false});
    let key = |keys: &str| json!({"action": "key", "keys": keys, "sure": true, "look": false});
    for (heard, front, wanted) in [
        ("Scroll down.", "notepad", scroll("down", 5)),
        ("scroll up", "WindowsTerminal", scroll("up", 5)),
        ("Scroll down a little.", "chrome", scroll("down", 2)),
        ("scroll up a lot", "chrome", scroll("up", 15)),
        (
            "Hey Regent, scroll right please",
            "EXCEL",
            scroll("right", 5),
        ),
        ("Page down.", "Acrobat", key("pagedown")),
        ("Go to the top of the page", "chrome", key("ctrl+home")),
        ("scroll to the bottom", "Code", key("ctrl+end")),
        ("Undo!", "notepad", key("ctrl+z")),
        ("redo", "WINWORD", key("ctrl+y")),
        ("Next tab", "chrome", key("ctrl+tab")),
        ("go to the previous tab", "msedge", key("ctrl+shift+tab")),
        ("Can you open a new tab?", "firefox", key("ctrl+t")),
        ("Okay, go back.", "brave", key("alt+left")),
        ("go forward", "chrome", key("alt+right")),
        ("Reload the page, please.", "chrome", key("f5")),
        ("Zoom in", "chrome", key("ctrl+add")),
        ("zoom out", "chrome", key("ctrl+subtract")),
        ("reset the zoom", "chrome", key("ctrl+0")),
    ] {
        assert_eq!(args(heard, front), Some(wanted), "{heard:?} in {front}");
    }
}

#[test]
fn it_says_what_it_did() {
    let said = |heard| instant_command(heard, "chrome").map(|c| c.said);
    assert_eq!(said("scroll down a bit").as_deref(), Some("Scrolled down."));
    assert_eq!(said("next tab").as_deref(), Some("Next tab."));
}

#[test]
fn an_installed_app_is_opened_by_name() {
    let apps: Vec<App> = App::listed("Google Chrome", "Chrome").into_iter().collect();
    let command = opening("Hey Regent, can you open Chrome, please?", &apps).unwrap();
    assert_eq!(
        command.args,
        json!({"action": "open", "name": "Google Chrome", "look": false})
    );
    assert_eq!(command.said, "Opening Google Chrome.");
    let office: Vec<App> = App::listed("Word", "word").into_iter().collect();
    assert!(opening("Open Word.", &office).is_some());
    assert!(
        opening_early("Open Word", &office).is_none(),
        "Ctrl + Alt is held: Word would offer its safe mode"
    );
    assert!(opening_early("Open Chrome,", &apps).is_some());
    for heard in ["Open Chrome and go to the news", "Open a new tab", "Chrome"] {
        assert_eq!(opening(heard, &apps), None, "{heard:?}");
    }
}

/// "Undo" after Regent moved a file, "zoom in" after it showed a picture.
#[test]
fn some_words_may_be_about_what_regent_just_did() {
    let unclear = |heard| instant_command(heard, "chrome").map(|c| c.unclear);
    for heard in ["undo", "redo", "go back", "go forward", "zoom in"] {
        assert_eq!(unclear(heard), Some(true), "{heard}");
    }
    for heard in ["scroll down", "page up", "next tab", "reload"] {
        assert_eq!(unclear(heard), Some(false), "{heard}");
    }
}

/// The plan's bar: no ordinary question or longer request is ever taken for a
/// command. Each of these holds a command's words.
#[test]
fn ordinary_talk_is_left_to_the_model() {
    for heard in [
        "",
        "please",
        "How do I scroll down?",
        "How do I undo in Photoshop?",
        "Scroll down and click sign in",
        "Scroll down until you see the price",
        "scroll down to the comments",
        "Don't scroll down",
        "What does scroll down mean?",
        "Is there a next tab?",
        "Open a new tab and search for shoes",
        "Close it",
        "Click on it",
        "Click a link about shoes and read it to me",
        "Type a letter to my landlord",
        "Type hello in the search box",
        "Type it again",
        "Type hello and send it",
        "Where am I?",
        "Where is this from?",
        "Go back to the first question",
        "Go back to what you said",
        "Can you go back over that again?",
        "Undo that",
        "Undo the last three changes you made",
        "Take me back",
        "Zoom in on the chart",
        "Zoom meeting at five",
        "Should I reload the page?",
        "Refresh my memory",
        "What's on the next page?",
        "Next",
        "Back",
        "Top",
        "Down",
        "Page",
        "Tell me about the top of the page",
        "The new tab is slow",
        "What time is it?",
        "Explain this",
        "Search for flights to Tokyo",
        "Read this page to me",
        "Scroll",
        "Mag-scroll down",
    ] {
        assert_eq!(args(heard, "chrome"), None, "{heard:?}");
    }
}

#[test]
fn a_key_means_something_else_in_other_apps() {
    // Reload is "start debugging" in an editor, and Undo suspends a program
    // in a terminal.
    assert_eq!(args("reload", "Code"), None);
    assert_eq!(args("go back", "Photoshop"), None);
    assert_eq!(args("undo", "WindowsTerminal"), None);
    assert_eq!(args("go to the top", "powershell"), None);
    assert!(args("scroll up", "powershell").is_some());
}
