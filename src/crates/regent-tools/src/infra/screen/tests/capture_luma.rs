use super::clip;
use crate::domain::pointing::Rect;

const fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

const PRIMARY: Rect = rect(0, 0, 2560, 1600);
const LEFT: Rect = rect(-1920, 0, 1920, 1080);

#[test]
fn a_window_inside_its_monitor_is_kept_whole() {
    let window = rect(400, 300, 800, 600);
    assert_eq!(clip(window, &[PRIMARY, LEFT]), Some(window));
}

#[test]
fn a_maximised_window_is_cut_to_its_monitor() {
    // Maximised windows hang their invisible borders a few pixels outside.
    let window = rect(-8, -8, 2576, 1616);
    assert_eq!(clip(window, &[PRIMARY, LEFT]), Some(PRIMARY));
}

#[test]
fn a_window_on_the_left_monitor_keeps_its_negative_origin() {
    let window = rect(-1500, 100, 600, 400);
    assert_eq!(clip(window, &[PRIMARY, LEFT]), Some(window));
}

#[test]
fn nothing_worth_comparing_falls_back() {
    // Centre off every monitor, or a sliver too thin to show a change.
    assert_eq!(clip(rect(5000, 5000, 100, 100), &[PRIMARY]), None);
    assert_eq!(clip(rect(100, 100, 400, 10), &[PRIMARY]), None);
}
