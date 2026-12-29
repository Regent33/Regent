//! Unit tests for `pointer::place` (repo convention: tests/ folder via #[path]).
use super::*;

/// A 150% laptop (2880x1800 physical) left of a 100% monitor at the origin.
fn desk() -> [Monitor; 2] {
    [
        Monitor {
            x: -2880,
            y: 0,
            width: 2880,
            height: 1800,
            scale: 1.5,
        },
        Monitor {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
        },
    ]
}

#[test]
fn a_point_maps_into_its_own_monitors_logical_pixels() {
    let placed = place((-1440, 900), Some((-2700, 300)), &desk()).unwrap();
    assert_eq!(placed.monitor, 0);
    assert_eq!(placed.to, (960.0, 600.0), "physical 1440,900 at 150%");
    assert_eq!(
        placed.from,
        (120.0, 200.0),
        "the cursor is on the same monitor"
    );
}

#[test]
fn the_pointer_flies_in_from_nearby_when_the_cursor_is_elsewhere() {
    let placed = place((100, 100), Some((-2700, 300)), &desk()).unwrap();
    assert_eq!(placed.monitor, 1);
    assert_eq!(placed.to, (100.0, 100.0));
    assert_eq!(placed.from, (0.0, 190.0), "offset, kept on the monitor");
}

#[test]
fn a_point_on_no_monitor_is_no_pointer() {
    assert!(place((5000, 5000), None, &desk()).is_none());
    assert!(place((0, 0), None, &[]).is_none());
}
