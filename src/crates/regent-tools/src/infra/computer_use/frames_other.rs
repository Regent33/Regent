//! Windows are moved by Regent on Windows only, for now.

use crate::domain::pointing::Rect;

pub(super) fn seen(_: isize) -> Option<Rect> {
    None
}
pub(super) fn edge(_: isize, _: (i32, i32)) -> Option<(i32, i32)> {
    None
}
pub(super) fn is_full_or_away(_: isize) -> bool {
    false
}
pub(super) fn restore(_: isize) {}
pub(super) fn put(_: isize, _: Rect) -> Result<(), String> {
    Err("windows are moved on Windows only, for now".into())
}
pub(super) fn screens() -> Vec<Rect> {
    Vec::new()
}
