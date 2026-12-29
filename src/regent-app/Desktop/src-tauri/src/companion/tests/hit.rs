use super::{over, Rect};
use crate::overlay::Monitor;

const BUTTON: Rect = Rect {
    x: 100.0,
    y: 50.0,
    width: 28.0,
    height: 28.0,
};

#[test]
fn the_cursor_is_over_the_button_at_any_scale() {
    let flat = Monitor {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        scale: 1.0,
    };
    assert!(over((110, 60), flat, BUTTON));
    assert!(!over((90, 60), flat, BUTTON));
    // A 150% monitor to the right of it: physical pixels, page CSS pixels.
    let hidpi = Monitor {
        x: 1920,
        y: 0,
        width: 2880,
        height: 1620,
        scale: 1.5,
    };
    assert!(over((1920 + 165, 90), hidpi, BUTTON));
    assert!(!over((1920 + 110, 60), hidpi, BUTTON));
}
