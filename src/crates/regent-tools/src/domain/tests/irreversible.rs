//! Which screen actions are asked about because they can't be taken back.
use super::*;

fn place(app: &str, title: &str, focus: Focus) -> Place {
    Place {
        app: app.into(),
        title: title.into(),
        focus: Some(focus),
    }
}

fn writing() -> Focus {
    Focus {
        text: true,
        ..Focus::default()
    }
}

#[test]
fn a_button_is_known_by_what_its_name_starts_with() {
    for (name, what) in [
        ("Send", Final::Send),
        ("Send \u{202a}(Ctrl-Enter)\u{202c}", Final::Send),
        ("Send message", Final::Send),
        ("Submit", Final::Send),
        ("Publish now", Final::Send),
        ("Post", Final::Send),
        ("Delete", Final::Delete),
        ("Delete forever", Final::Delete),
        ("Move to Recycle Bin", Final::Delete),
        ("Empty Recycle Bin", Final::Delete),
        ("Uninstall", Final::Delete),
        ("Pay $20.00", Final::Pay),
        ("Buy now", Final::Pay),
        ("Place your order", Final::Pay),
        ("Send money", Final::Pay),
        ("Don't Save", Final::Unsaved),
        ("Don’t save", Final::Unsaved),
        ("Discard draft", Final::Unsaved),
    ] {
        assert_eq!(pressed(name, None), Some(what), "{name}");
    }
}

#[test]
fn opening_and_reading_are_never_asked_about() {
    for name in [
        "",
        "Open",
        "Search",
        "Next",
        "Save",
        "Cancel",
        "Sent",
        "Sent Items",
        "Deleted Items",
        "Drafts",
        "Trash",
        "Settings",
        "Payments",
        "Payment methods",
        "Buyers",
        "New message",
        "Compose",
        "Posts",
        "Post 3 of 12",
        "Reply",
        "Comment",
        "Format",
        "Share",
        "Checkout",
        "Send Ana the numbers before the meeting on Friday",
        "Delete key not working? Here is how to fix it",
    ] {
        assert_eq!(pressed(name, None), None, "{name}");
    }
}

#[test]
fn reply_and_comment_send_only_once_something_is_written() {
    for name in ["Reply", "Comment"] {
        assert_eq!(pressed(name, Some(&Focus::default())), None);
        assert_eq!(pressed(name, Some(&writing())), Some(Final::Send));
    }
}

#[test]
fn a_description_counts_where_the_screen_gives_no_name() {
    for (target, what) in [
        ("the Send button", Some(Final::Send)),
        (
            "the blue Send button at the bottom right",
            Some(Final::Send),
        ),
        ("Delete in the menu", Some(Final::Delete)),
        ("the red Delete account link", Some(Final::Delete)),
        ("Pay now button", Some(Final::Pay)),
        ("the search box", None),
        ("the first post", None),
        ("the chat where Ana asks to send the files", None),
        ("the Sent folder", None),
        ("the video about how to delete an account", None),
        ("the trash folder in the sidebar", None),
    ] {
        assert_eq!(described(target), what, "{target}");
    }
}

#[test]
fn enter_sends_in_a_chat_and_presses_the_button_that_has_focus() {
    let enter = |place: &Place| keyed("Enter", place);
    let chat = "Ana | Messenger - Google Chrome";
    assert_eq!(
        enter(&place("WhatsApp", "WhatsApp", writing())),
        Some(Final::Send)
    );
    assert_eq!(enter(&place("chrome", chat, writing())), Some(Final::Send));
    assert_eq!(
        enter(&place("chrome", "regent - Google Search", writing())),
        None
    );
    assert_eq!(
        enter(&place("notepad", "Untitled - Notepad", writing())),
        None
    );
    assert_eq!(enter(&Place::default()), None);
    let button = |name: &str| Focus {
        button: Some(name.into()),
        ..Focus::default()
    };
    let dialog = |name| place("explorer", "Delete File", button(name));
    assert_eq!(enter(&dialog("Delete")), Some(Final::Delete));
    assert_eq!(keyed("space", &dialog("Delete")), Some(Final::Delete));
    assert_eq!(enter(&dialog("Cancel")), None);
    // The button outranks the app: Enter on "Settings" in a chat opens it.
    assert_eq!(enter(&place("slack", "Slack", button("Settings"))), None);
}

#[test]
fn shortcuts_that_send_or_delete_are_known_by_the_app() {
    let mail = place("olk", "Inbox - Outlook", writing());
    let gmail = place(
        "chrome",
        "Inbox (3) - Gmail - Google Chrome",
        Focus::default(),
    );
    let files = place("explorer", "Documents - File Explorer", Focus::default());
    assert_eq!(keyed("ctrl + enter", &mail), Some(Final::Send));
    assert_eq!(keyed("Alt+S", &mail), Some(Final::Send));
    assert_eq!(keyed("Control+Return", &gmail), Some(Final::Send));
    for combo in ["Delete", "shift+delete", "ctrl+d"] {
        assert_eq!(keyed(combo, &files), Some(Final::Delete), "{combo}");
    }
    assert_eq!(keyed("delete", &gmail), Some(Final::Delete));
    // Editing text, or a document, can be undone.
    assert_eq!(keyed("delete", &mail), None);
    assert_eq!(
        keyed(
            "delete",
            &place("winword", "Letter - Word", Focus::default())
        ),
        None
    );
    for combo in ["pagedown", "ctrl+t", "tab", "escape", "ctrl+d", "ctrl+s"] {
        assert_eq!(keyed(combo, &gmail), None, "{combo}");
    }
}

#[test]
fn typing_is_asked_about_for_a_password_a_sent_line_and_a_harmful_command() {
    let password = Focus {
        text: true,
        password: true,
        ..Focus::default()
    };
    assert_eq!(
        typed("hunter2", &place("chrome", "Sign in", password)),
        Some(Final::Password)
    );
    let chat = place("Slack", "general - Slack", writing());
    assert_eq!(typed("hello", &chat), None);
    assert_eq!(typed("hello\n", &chat), Some(Final::Send));
    let shell = place("WindowsTerminal", "PowerShell", writing());
    assert_eq!(typed("dir", &shell), None);
    assert_eq!(typed("rm -rf /", &shell), Some(Final::Command));
    assert_eq!(
        typed("rm -rf /", &place("notepad", "Notes", writing())),
        None
    );
}

#[test]
fn closing_is_asked_about_when_the_title_marks_unsaved_work() {
    for title in [
        "*Untitled - Notepad",
        "● main.rs - Regent - Visual Studio Code",
        "photo.psd @ 100% (RGB/8) * - Adobe Photoshop",
        "Query1.sql* — SQL Studio",
    ] {
        assert_eq!(closed(title), Some(Final::Unsaved), "{title}");
    }
    for title in [
        "",
        "Untitled - Notepad",
        "2 * 3 = 6 - Google Search - Google Chrome",
    ] {
        assert_eq!(closed(title), None, "{title}");
    }
    let editor = place("code", "● main.rs - Visual Studio Code", writing());
    assert_eq!(keyed("ctrl+f4", &editor), Some(Final::Unsaved));
}

#[test]
fn a_drop_on_the_bin_deletes() {
    assert_eq!(dropped_on("Recycle Bin"), Some(Final::Delete));
    assert_eq!(dropped_on("Trash"), Some(Final::Delete));
    assert_eq!(dropped_on("Documents"), None);
    assert_eq!(dropped_on("Binders"), None);
}
