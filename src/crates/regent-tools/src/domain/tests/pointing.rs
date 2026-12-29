//! Unit tests for `pointing` (file-size rule; same module tree via #[path]).
use super::*;

#[test]
fn a_point_tag_is_read_with_its_label_and_screen() {
    assert_eq!(
        parse_point("open the inspector [POINT:1100,42:color inspector]"),
        Some(PointTag {
            x: 1100,
            y: 42,
            label: Some("color inspector".into()),
            screen: None,
        })
    );
    assert_eq!(
        parse_point("[POINT:400,300:terminal:screen2]").map(|p| p.screen),
        Some(Some(2))
    );
    assert_eq!(
        parse_point("[POINT: 12 , 34 ]").map(|p| (p.x, p.y, p.label)),
        Some((12, 34, None))
    );
}

#[test]
fn no_point_or_an_explicit_none_reads_as_nothing() {
    assert_eq!(parse_point("[POINT:none]"), None);
    assert_eq!(parse_point("html is the skeleton of a page"), None);
    assert_eq!(
        parse_point("[POINT:-5,10:x]"),
        None,
        "negative is not a pixel"
    );
}

fn monitor() -> Rect {
    Rect {
        x: -2880,
        y: 0,
        width: 2880,
        height: 1620,
    }
}

#[test]
fn an_image_point_maps_onto_its_monitor() {
    assert_eq!(to_screen((683, 384), (1366, 768), monitor()), (-1440, 810));
    assert_eq!(to_screen((0, 0), (1366, 768), monitor()), (-2880, 0));
}

#[test]
fn a_point_past_the_image_edge_stays_on_the_monitor() {
    assert_eq!(to_screen((1366, 768), (1366, 768), monitor()), (-1, 1619));
    assert_eq!(to_screen((9999, 9999), (1366, 768), monitor()), (-1, 1619));
}

fn found(name: &str, x: i32, y: i32) -> Candidate {
    Candidate {
        name: name.into(),
        rect: Rect {
            x,
            y,
            width: 20,
            height: 10,
        },
    }
}

#[test]
fn an_exact_name_beats_a_partial_one() {
    let cands = [found("Save as…", 0, 0), found("Save", 500, 500)];
    let pick = choose_candidate(&cands, "save", Some((1, 1))).unwrap();
    assert_eq!(pick.name, "Save", "exact wins even when farther away");
}

#[test]
fn among_equal_matches_the_nearest_to_the_hint_wins() {
    let cands = [found("Save", 1000, 1000), found("Save", 10, 10)];
    let pick = choose_candidate(&cands, "Save", Some((0, 0))).unwrap();
    assert_eq!(pick.rect.x, 10);
}

#[test]
fn nothing_named_like_the_target_is_no_candidate() {
    let cands = [found("Open", 0, 0)];
    assert!(choose_candidate(&cands, "Export", None).is_none());
    assert!(choose_candidate(&[], "Export", None).is_none());
}

/// Owner repro 2026-10-18: "where's After Effects" missed the taskbar button,
/// whose name is "Adobe After Effects 2026 pinned".
#[test]
fn a_taskbar_app_is_found_by_the_name_people_say() {
    let cands = [found("Adobe After Effects 2026 pinned", 1284, 1528)];
    let pick = choose_candidate(&cands, "After Effects", None).unwrap();
    assert_eq!(pick.rect.x, 1284);
}

#[test]
fn a_match_must_start_a_word() {
    let cands = [found("Extensions - 2 require restart", 11, 454)];
    assert!(
        choose_candidate(&cands, "Start", None).is_none(),
        "not re-START"
    );
    let close = [found("Close", 2530, 15)];
    assert!(
        choose_candidate(&close, "c", None).is_none(),
        "the label c is not Close"
    );
    let weather = [found("Widgets 27°C Mostly cloudy", 123, 1564)];
    assert!(
        choose_candidate(&weather, "c", None).is_none(),
        "a letter or two only matches exactly"
    );
    let key = [found("C", 40, 40)];
    assert!(
        choose_candidate(&key, "c", None).is_some(),
        "exactly is fine"
    );
}

#[test]
fn among_partial_matches_the_closest_name_wins() {
    let cands = [
        found("DaVinci Resolve - 2 running windows pinned", 10, 10),
        found("Privacy Microphone in use by: DaVinci Resolve", 20, 20),
        found("DaVinci Resolve", 900, 900),
    ];
    let pick = choose_candidate(&cands, "DaVinci", Some((0, 0))).unwrap();
    assert_eq!(
        pick.name, "DaVinci Resolve",
        "fewest extra words, though farthest"
    );
}

/// The pointer's label is the app's name, not Windows' taskbar state.
#[test]
fn a_taskbar_buttons_state_is_not_part_of_its_name() {
    assert_eq!(
        display_name("Adobe After Effects 2026 pinned"),
        "Adobe After Effects 2026"
    );
    assert_eq!(
        display_name("DaVinci Resolve - 2 running windows pinned"),
        "DaVinci Resolve"
    );
    assert_eq!(display_name("Notes - 1 running window"), "Notes");
    assert_eq!(display_name("Save"), "Save");
    assert_eq!(
        display_name("Q3 - Plan"),
        "Q3 - Plan",
        "an ordinary dash stays"
    );
}

#[test]
fn a_box_tag_gives_the_outline_to_mark() {
    let answer = "[POINT:600,400:hypotenuse] [BOX:250,150,950,650]";
    assert_eq!(parse_box(answer), Some((250, 150, 950, 650)));
    assert_eq!(parse_box("[BOX: 1, 2 , 30,40 ]"), Some((1, 2, 30, 40)));
    assert_eq!(parse_box("[BOX:300,100,200,400]"), None, "inside out");
    assert_eq!(parse_box("[BOX:10,10,10,40]"), None, "no width");
    assert_eq!(parse_box("[POINT:1,2]"), None);
}

#[test]
fn a_line_tag_gives_both_ends() {
    assert_eq!(
        parse_line("[POINT:5,5:c] [LINE:10,200,300,40]"),
        Some((10, 200, 300, 40))
    );
    assert_eq!(parse_line("[LINE:7,7,7,7]"), None, "a dot is not a line");
    assert_eq!(parse_line("[BOX:1,2,3,4]"), None);
}

#[test]
fn ui_automation_searches_a_name_never_a_description() {
    assert_eq!(
        uia_name(Some(" Layout "), "the Layout tab in the ribbon"),
        Some("Layout")
    );
    assert_eq!(uia_name(None, "Font size"), Some("Font size"));
    assert_eq!(uia_name(None, "the Layout tab in the Word ribbon"), None);
    assert_eq!(uia_name(Some(""), "the slanted side of the triangle"), None);
    assert_eq!(uia_name(None, "  "), None);
}

#[test]
fn a_screen_point_maps_into_the_screenshot_and_back() {
    let left = Rect {
        x: -2880,
        y: 0,
        width: 2880,
        height: 1620,
    };
    let at = to_image((-1440, 810), (1366, 768), left);
    assert_eq!(at, Some((683, 384)));
    let back = at.map(|p| to_screen(p, (1366, 768), left));
    assert_eq!(back, Some((-1440, 810)));
    assert_eq!(
        to_image((10, 10), (1366, 768), left),
        None,
        "another monitor"
    );
}

#[test]
fn a_quoted_name_in_the_target_is_found() {
    let target = "the black \"Get started free\" button in the top nav";
    assert_eq!(quoted(target), Some("Get started free"));
    assert_eq!(quoted("the \u{201C}Layout\u{201D} tab"), Some("Layout"));
    assert_eq!(
        quoted("VS Code's Extensions icon"),
        None,
        "an apostrophe is no quote"
    );
    assert_eq!(quoted("an \"unclosed quote"), None);
    assert_eq!(quoted("an empty \"  \" pair"), None);
}
