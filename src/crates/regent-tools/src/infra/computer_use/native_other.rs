//! Off Windows the native backend refuses every action before it gets here.

use super::plan::Event;

const NO: &str = "native mouse and keyboard input is Windows-only";

pub(super) fn front() -> isize {
    0
}
pub(super) fn is_panel(_: isize) -> bool {
    false
}
pub(super) fn pid(_: isize) -> u32 {
    0
}
pub(super) fn middle(_: isize) -> (i32, i32) {
    (0, 0)
}
pub(super) fn char_key(_: char) -> Option<(u8, bool)> {
    None
}
pub(super) fn clipboard_changes() -> u32 {
    0
}
pub(super) fn mouse_held() -> bool {
    false
}
pub(super) fn send(_: &[Event]) -> Result<(), String> {
    Err(NO.into())
}
pub(super) async fn focus(_: i64) -> Result<String, String> {
    Err(NO.into())
}
