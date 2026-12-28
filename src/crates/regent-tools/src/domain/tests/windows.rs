use super::*;
use crate::domain::pointing::Rect;

fn window(id: isize, program: &str, about: &str, title: &str) -> Window {
    Window {
        id,
        owner: id,
        program: program.into(),
        about: about.into(),
        title: title.into(),
        rect: Rect {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        },
        solid: true,
    }
}

fn open() -> Vec<Window> {
    vec![
        window(1, "chrome", "Google Chrome", "News - Google Chrome"),
        window(2, "WINWORD", "Microsoft Word", "Letter - Word"),
        window(
            3,
            "chrome",
            "Google Chrome",
            "(2) Inbox - Gmail - Google Chrome",
        ),
        window(
            4,
            "Code",
            "Visual Studio Code",
            "main.rs - Chrome - Visual Studio Code",
        ),
        window(5, "explorer", "Windows Explorer", "Letters - File Explorer"),
        window(
            6,
            "ApplicationFrameHost",
            "Application Frame Host",
            "Calculator",
        ),
        window(7, "editor", "", "Plan"),
        window(8, "viewer", "", "Plan"),
    ]
}

#[test]
fn an_app_is_brought_forward_by_the_name_people_say() {
    let open = open();
    for (name, id) in [
        ("Chrome", Some(1)),
        ("google chrome", Some(1)),
        ("Word", Some(2)),
        ("VS Code", Some(4)),
        ("Gmail", Some(3)),
        ("the calculator", Some(6)),
        ("explorer", Some(5)),
        // A part of its title, when it is one program's.
        ("letter word", Some(2)),
        // Two programs show something called that.
        ("Plan", None),
        ("Excel", None),
        ("", None),
        ("window", None),
    ] {
        assert_eq!(to_front(&open, name).map(|w| w.id), id, "{name:?}");
    }
}

/// The window that would be acted on, with the one numbered `front` in front.
fn acted_on(front: isize, name: Option<&str>, what: For) -> Option<isize> {
    wanted(&open(), front, name, what).ok().map(|w| w.id)
}

#[test]
fn this_window_is_the_one_in_front_and_never_regents_or_the_desktop() {
    // Regent's own, the desktop and the taskbar are in no list of open apps.
    const NOT_LISTED: isize = 99;
    for what in [For::Change, For::Front] {
        assert_eq!(acted_on(2, None, what), Some(2));
        assert_eq!(acted_on(NOT_LISTED, None, what), None);
        assert_eq!(acted_on(0, None, what), None);
    }
}

#[test]
fn this_tab_is_never_one_of_a_window_behind() {
    // Word is in front: its own window, which may have no tabs.
    assert_eq!(acted_on(2, None, For::ThisTab), Some(2));
    assert_eq!(acted_on(3, None, For::ThisTab), Some(3));
    // Regent is in front, and there are two browser windows: which one?
    assert_eq!(acted_on(99, None, For::ThisTab), None);
    let one: Vec<Window> = open().into_iter().filter(|w| w.id != 3).collect();
    assert_eq!(wanted(&one, 99, None, For::ThisTab).unwrap().id, 1);
    // A tab with a name is looked for in the browser.
    assert_eq!(acted_on(2, None, For::NamedTab), Some(1));
    assert_eq!(acted_on(3, None, For::NamedTab), Some(3));
}

#[test]
fn which_of_several_to_close_is_not_a_guess() {
    let open = open();
    let ids = |name: &str| -> Vec<isize> {
        let found = windows_called(&open, name);
        found.iter().map(|w| w.id).collect()
    };
    assert_eq!(ids("Chrome"), [1, 3]);
    assert_eq!(ids("Word"), [2]);
    assert_eq!(acted_on(1, Some("Chrome"), For::Change), None);
    assert_eq!(acted_on(1, Some("Chrome"), For::Front), Some(1));
    assert_eq!(acted_on(1, Some("Word"), For::Change), Some(2));
    // "Close Gmail" is about that page, not the window with every other tab.
    let page = |name: &str| wanted(&open, 1, Some(name), For::Change).map(|w| (w.id, w.page));
    assert_eq!(page("Gmail"), Ok((3, true)));
    assert_eq!(page("Word"), Ok((2, false)));
    assert_eq!(page("Calculator"), Ok((6, false)));
    let why = wanted(&open, 1, Some("Chrome"), For::Change).unwrap_err();
    assert!(
        why.contains("Give window_id: 1") && why.contains("3 ("),
        "{why}"
    );
}
