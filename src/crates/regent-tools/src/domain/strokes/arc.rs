//! The arc of a path.

use super::Point;
use std::f32::consts::TAU;

/// Straight pieces in a whole turn.
const TURN: usize = 64;

/// From the two ends to the middle and the angles, as the SVG standard
/// has it (appendix B.2.4).
pub(super) fn arc(
    from: Point,
    (mut rx, mut ry): Point,
    tilt: f32,
    (large, sweep): (bool, bool),
    to: Point,
) -> Vec<Point> {
    if rx < 1e-6 || ry < 1e-6 || from == to {
        return vec![to];
    }
    let (sin, cos) = tilt.sin_cos();
    let half = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let x = cos * half.0 + sin * half.1;
    let y = cos * half.1 - sin * half.0;
    let far = (x / rx).powi(2) + (y / ry).powi(2);
    if far > 1.0 {
        (rx, ry) = (rx * far.sqrt(), ry * far.sqrt());
    }
    let (a, b) = ((rx * y).powi(2), (ry * x).powi(2));
    let root = (((rx * ry).powi(2) - a - b) / (a + b)).max(0.0).sqrt();
    let root = if large == sweep { -root } else { root };
    let (mx, my) = (root * rx * y / ry, -root * ry * x / rx);
    let middle = (
        cos * mx - sin * my + (from.0 + to.0) / 2.0,
        sin * mx + cos * my + (from.1 + to.1) / 2.0,
    );
    let starts = ((y - my) / ry).atan2((x - mx) / rx);
    let mut turn = ((-y - my) / ry).atan2((-x - mx) / rx) - starts;
    if sweep && turn < 0.0 {
        turn += TAU;
    } else if !sweep && turn > 0.0 {
        turn -= TAU;
    }
    let pieces = (turn.abs() / TAU * TURN as f32).ceil().max(2.0) as usize;
    let on = |i: usize| {
        let (s, c) = (starts + turn * i as f32 / pieces as f32).sin_cos();
        (
            middle.0 + cos * rx * c - sin * ry * s,
            middle.1 + sin * rx * c + cos * ry * s,
        )
    };
    (1..pieces).map(on).chain([to]).collect()
}
