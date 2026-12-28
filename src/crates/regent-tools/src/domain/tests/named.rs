use super::*;

fn thing(name: &str, x: i32, kind: Kind) -> Named {
    Named {
        name: name.into(),
        rect: Rect {
            x,
            y: 10,
            width: 80,
            height: 30,
        },
        kind,
        enabled: true,
    }
}

fn pick(target: &str, found: &[Named]) -> Option<i32> {
    the_one(&names_in(target), found, |_| true)
        .one()
        .map(|n| n.rect.x)
}

#[test]
fn a_name_is_the_same_with_dots_a_shortcut_or_the_word_for_its_kind() {
    let found = [
        thing("Save As… (Ctrl+Shift+S)", 0, Kind::Control),
        thing("&Export...", 100, Kind::Control),
        thing("Sign in", 200, Kind::Control),
        thing("+", 300, Kind::Control),
    ];
    for (target, x) in [
        ("save as", Some(0)),
        ("the Export button", Some(100)),
        ("sign in link", Some(200)),
        ("signin", Some(200)),
        ("+", Some(300)),
        ("save", None),
        ("button", None),
        ("the link", None),
        ("-", None),
        ("", None),
    ] {
        assert_eq!(pick(target, &found), x, "{target:?}");
    }
}

/// The owner's Paint call, 2026-12-27.
#[test]
fn a_tool_is_found_by_its_name_and_a_dropdown_is_no_bucket() {
    let paint = [
        thing("Fill", 0, Kind::Control),
        thing("Rectangle", 100, Kind::Control),
        thing("Rounded rectangle", 200, Kind::Control),
        thing("Shape fill", 300, Kind::Control),
        thing("Red", 400, Kind::Control),
    ];
    for (target, x) in [
        ("Rectangle shape tool", Some(100)),
        ("the rectangle tool", Some(100)),
        ("Fill", Some(0)),
        ("Fill dropdown", None),
        ("Shape fill dropdown", Some(300)),
        ("red color", Some(400)),
    ] {
        assert_eq!(pick(target, &paint), x, "{target:?}");
    }
}

#[test]
fn a_menu_called_menu_is_found_by_its_whole_name() {
    let found = [
        thing("Start menu", 0, Kind::Control),
        thing("Start", 100, Kind::Control),
    ];
    assert_eq!(pick("Start menu", &found), Some(0));
    assert_eq!(pick("Start", &found), Some(100));
}

#[test]
fn two_of_one_name_are_nobodys_guess() {
    let two = [
        thing("Apply", 0, Kind::Control),
        thing("Apply", 200, Kind::Control),
    ];
    assert_eq!(pick("Apply", &two), None);
    // Unless only one of them can be seen.
    let one = the_one(&names_in("Apply"), &two, |n| n.rect.x == 200);
    assert_eq!(one.one().map(|n| n.rect.x), Some(200));
    // Covered by something: not there to click.
    assert_eq!(the_one(&names_in("Apply"), &two, |_| false), Sight::Unclear);
    assert_eq!(the_one(&names_in("Ok"), &two, |_| true), Sight::Nothing);
}

#[test]
fn a_control_comes_before_the_words_that_name_it() {
    let form = [
        thing("Email", 0, Kind::Other),
        thing("Email", 200, Kind::Control),
    ];
    assert_eq!(pick("Email", &form), Some(200));
    // The words on a row and the row itself are one place.
    let row = [
        thing("Row 3", 0, Kind::Control),
        thing("Row 3", 20, Kind::Control),
    ];
    assert_eq!(pick("Row 3", &row), Some(0));
}

#[test]
fn a_place_beside_something_is_not_the_thing_itself() {
    for (target, name, another) in [
        ("the box next to Save", "Save", true),
        ("the second Apply button", "Apply", true),
        ("the Next button", "Next", false),
        ("the blue Save button", "Save", false),
        ("Save in the other window", "Save", true),
    ] {
        assert_eq!(asks_for_another(target, name), another, "{target}");
    }
}

#[test]
fn a_tab_is_known_by_whole_words_of_its_title() {
    for (title, part, has) in [
        ("Inbox (3) - Gmail", "gmail", true),
        ("Google Docs - Home", "google docs", true),
        ("Cart", "art", false),
        ("Next.js docs", "", false),
    ] {
        assert_eq!(in_whole_words(title, part), has, "{part} in {title}");
    }
}

#[test]
fn what_a_target_speaks_of() {
    for (target, name, is) in [
        ("Size dropdown next to Dark roast", "Size", true),
        ("Save button", "Save", true),
        ("Save", "Save As…", true),
        ("Large", "Size", false),
        ("the blue arrow", "", false),
    ] {
        assert_eq!(speaks_of(target, name), is, "{target} / {name}");
    }
}
