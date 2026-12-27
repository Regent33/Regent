use super::*;

const fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// A laptop, and a second screen to its left that is higher up.
const LEFT: Rect = rect(-1920, -200, 1920, 1040);
const MAIN: Rect = rect(0, 0, 2561, 1520);
const SCREENS: &[Rect] = &[LEFT, MAIN];
const NOW: Rect = rect(300, 200, 1000, 800);

fn put(words: &str, now: Rect) -> Rect {
    let place = Place::named(words).unwrap_or_else(|| panic!("{words}"));
    place.rect(now, SCREENS).unwrap()
}

#[test]
fn halves_and_quarters_fill_the_screen_the_window_is_on() {
    for (words, wanted) in [
        ("left half", rect(0, 0, 1280, 1520)),
        // The odd pixel goes to the right one: no gap between two halves.
        ("the right side", rect(1280, 0, 1281, 1520)),
        ("top", rect(0, 0, 2561, 760)),
        (
            "Bottom-Right corner of the screen",
            rect(1280, 760, 1281, 760),
        ),
        ("upper left quarter", rect(0, 0, 1280, 760)),
    ] {
        assert_eq!(put(words, NOW), wanted, "{words}");
    }
    let on_the_left = rect(-1500, 0, 600, 400);
    assert_eq!(put("left", on_the_left), rect(-1920, -200, 960, 1040));
}

#[test]
fn the_next_screen_gets_the_same_part_of_it() {
    let half = put("left half", NOW);
    let there = put("next monitor", half);
    assert_eq!(there.x, LEFT.x);
    assert_eq!((there.y, there.height), (LEFT.y, LEFT.height));
    assert!((there.width - 960).abs() <= 1, "{there:?}");
    let only = Place::NextScreen.rect(NOW, &[MAIN]).unwrap_err();
    assert!(only.contains("only one screen"), "{only}");
}

#[test]
fn smaller_and_larger_keep_the_middle_and_stay_on_the_screen() {
    assert_eq!(put("smaller", NOW), rect(400, 280, 800, 640));
    assert_eq!(put("bigger", NOW), rect(175, 100, 1250, 1000));
    let corner = rect(1700, 900, 860, 620);
    let larger = put("larger", corner);
    assert!(larger.x + larger.width <= 2561 && larger.y + larger.height <= 1520);
    let mut tiny = NOW;
    for _ in 0..30 {
        tiny = put("smaller", tiny);
    }
    assert_eq!((tiny.width, tiny.height), LEAST);
}

#[test]
fn a_size_and_a_place_are_taken_as_they_are_or_refused() {
    assert_eq!(put("800x600", NOW), rect(300, 200, 800, 600));
    assert_eq!(put("center", NOW), rect(780, 360, 1000, 800));
    let at = |x, y, size| {
        let at = Some((x, y));
        Place::At { at, size }.rect(NOW, SCREENS)
    };
    assert_eq!(at(-1000, 10, None), Ok(rect(-1000, 10, 1000, 800)));
    assert!(at(9000, 10, None).unwrap_err().contains("no screen"));
    assert!(at(10, 5000, None).is_err());
    assert!(at(10, 10, Some((5, 5))).unwrap_err().contains("too small"));
}

#[test]
fn other_words_are_no_place() {
    for words in ["", "half", "monday", "left right", "top of my list", "axb"] {
        assert_eq!(Place::named(words), None, "{words}");
    }
}

#[test]
fn it_is_told_where_the_window_is() {
    let told = |words| Place::named(words).unwrap().told();
    assert_eq!(told("left half"), "It is on the left half now.");
    assert_eq!(told("bottom"), "It is on the bottom half now.");
    assert_eq!(told("top right"), "It is in the top right corner now.");
}

#[test]
fn a_drag_that_means_the_edge_takes_hold_of_it() {
    // Seen from (300, 200) to (1300, 1000).
    for (at, wanted) in [
        ((1295, 600), Some((1302, 600))),
        ((1299, 600), Some((1302, 600))),
        ((304, 600), Some((297, 600))),
        ((800, 996), Some((800, 1002))),
        ((1296, 997), Some((1302, 1002))),
        // A scroll bar, the title, and what is inside are left alone.
        ((1288, 600), None),
        ((800, 203), None),
        ((800, 600), None),
        ((1296, 100), None),
        ((1320, 600), None),
    ] {
        assert_eq!(edge(&NOW, at), wanted, "{at:?}");
    }
}
