//! Nothing is known about the windows of other systems yet.

pub(super) fn front() -> isize {
    0
}
pub(crate) fn window_at(_: i32, _: i32) -> isize {
    0
}
pub(super) fn owner_of(hwnd: isize) -> isize {
    hwnd
}
pub(super) fn process_of(_: isize) -> Option<String> {
    None
}
pub(super) fn title_of(_: isize) -> String {
    String::new()
}
pub(super) fn holds_point(_: i32, _: i32) -> Option<bool> {
    None
}
