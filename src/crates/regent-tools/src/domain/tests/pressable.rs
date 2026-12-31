use super::*;

fn at(name: &str, x: i32, y: i32) -> Thing {
    Thing {
        name: name.into(),
        rect: Rect {
            x,
            y,
            width: 30,
            height: 30,
        },
        enabled: true,
        ..Thing::default()
    }
}

fn group(name: &str, x: i32, width: i32) -> Thing {
    Thing {
        rect: Rect {
            x,
            y: 0,
            width,
            height: 150,
        },
        group: true,
        ..at(name, x, 0)
    }
}

/// Paint's ribbon as Windows gives it, shortened.
fn paint() -> Vec<Thing> {
    vec![
        at("File", 0, 200),
        group("Tools", 100, 200),
        Thing {
            on: Some(true),
            ..at("Pencil", 110, 10)
        },
        Thing {
            on: Some(false),
            ..at("Fill", 160, 10)
        },
        group("Shapes", 300, 400),
        // Each shape is a row of a list with a button in it.
        at("Rectangle", 310, 10),
        Thing {
            on: Some(false),
            ..at("Rectangle", 312, 12)
        },
        Thing {
            enabled: false,
            ..at("Shape fill", 400, 10)
        },
    ]
}

#[test]
fn the_names_come_in_their_groups_with_what_is_on_and_what_is_off() {
    assert_eq!(
        told(&paint(), 500).unwrap(),
        "File\nTools: Pencil (on), Fill\nShapes: Rectangle, Shape fill (greyed out)"
    );
}

#[test]
fn two_of_one_name_get_their_places() {
    let two = [at("Apply", 0, 0), at("Apply", 200, 0), at("Cancel", 300, 0)];
    assert_eq!(
        told(&two, 500).unwrap(),
        "Apply at (15, 15), Apply at (215, 15), Cancel"
    );
}

#[test]
fn a_long_list_is_cut_and_says_how_many_are_left_out() {
    let many: Vec<Thing> = (0..200)
        .map(|n| at(&format!("Story {n}"), n * 40, 0))
        .collect();
    let text = told(&many, 100).unwrap();
    assert!(text.chars().count() < 130, "{text}");
    assert!(
        text.starts_with("Story 0, Story 1") && text.ends_with(" more"),
        "{text}"
    );
    let told_of = text.matches("Story").count();
    assert!(
        text.ends_with(&format!("and {} more", 200 - told_of)),
        "{text}"
    );
}

#[test]
fn a_name_is_one_short_line_and_nothing_named_is_nothing_told() {
    let long = at(&format!("A row\nof {}", "words ".repeat(30)), 0, 0);
    let text = told(&[long], 500).unwrap();
    assert!(
        text.starts_with("A row of words") && text.ends_with('…'),
        "{text}"
    );
    assert!(text.chars().count() <= 49 && !text.contains('\n'));
    assert_eq!(told(&[at("  ", 0, 0), group("Tools", 0, 90)], 500), None);
    assert_eq!(told(&[], 500), None);
}

/// The house without a roof (the owner's call, 2026-12-27).
#[test]
fn a_sheet_to_draw_on_comes_with_its_edges() {
    let sheet = Thing {
        rect: Rect {
            x: 678,
            y: 462,
            width: 1200,
            height: 900,
        },
        ..group("Using Line tool on Canvas", 0, 0)
    };
    let things = [&paint()[..], std::slice::from_ref(&sheet)].concat();
    let text = told(&things, 500).unwrap();
    assert!(text.starts_with("File\nTools: Pencil (on)"), "{text}");
    assert!(
        text.ends_with(
            "\nArea \"Using Line tool on Canvas\", from (678, 462) to (1878, 1362): what you \
             draw or drop has to stay inside it"
        ),
        "{text}"
    );
    // A box with buttons in it is no sheet, nor is a small one.
    let form = [sheet.clone(), at("Save", 700, 500)];
    assert_eq!(told(&form, 500).unwrap(), "Using Line tool on Canvas: Save");
    assert_eq!(told(&[group("Empty", 0, 90)], 500), None);
}

/// The first look at a page gave the window's three buttons and nothing of the
/// page, so every click on it was a guess (2026-12-28).
#[test]
fn a_page_that_says_nothing_of_itself_yet_is_told_from_one_that_does() {
    let at = |x, y, width, height| Rect {
        x,
        y,
        width,
        height,
    };
    let thing = |name: &str, rect, page| Thing {
        name: name.into(),
        rect,
        group: page,
        enabled: true,
        on: None,
        page,
        holds: None,
    };
    let close = thing("Close", at(1100, 0, 40, 30), false);
    let page = thing("Corner coffee", at(0, 40, 1200, 900), true);
    let mut window = vec![close, page];
    assert!(undescribed(&window));
    window.push(thing("Find", at(20, 80, 200, 30), false));
    assert!(!undescribed(&window));
    assert!(!undescribed(&window[..1]), "a window without a page");
}

#[test]
fn what_can_be_set_comes_first_with_what_it_holds() {
    let field = |name: &str, x, holds: &str| Thing {
        holds: Some(holds.into()),
        ..at(name, x, 0)
    };
    let shop = [
        at("Add Dark roast", 200, 0),
        field("Size", 100, "Small"),
        field("Size", 300, "Large"),
        field("Note", 400, " "),
    ];
    assert_eq!(
        told(&shop, 500).unwrap(),
        "To set (action set, no click), with what each holds: Size = \"Small\" at (115, 15), Size = \"Large\" at \
         (315, 15), Note = nothing\nAdd Dark roast"
    );
}

/// Cut off, an address leads nowhere: "remember this website" (2026-12-31).
#[test]
fn the_address_in_a_browser_is_told_whole() {
    let address = "friv.com/z/games/fireboyandwatergirlice/game.html?from=search";
    let bar = |holds: &str| {
        let bar = Thing {
            holds: Some(holds.into()),
            ..at("Address and search bar", 100, 0)
        };
        told(&[bar], 500).unwrap()
    };
    assert!(bar(address).contains(&format!("= \"{address}\"")));
    assert!(bar(&"a long text. and/or ".repeat(9)).contains('…'));
    assert!(bar(&format!("a.example/{}", "x".repeat(900))).contains('…'));
}
