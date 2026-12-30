//! Apps are opened by name, and windows closed, on Windows only, for now.

const NO: &str = "windows are handled on Windows only, for now";

pub(super) fn windows() -> Vec<isize> {
    Vec::new()
}
pub(super) fn installed() -> Result<Vec<(String, String)>, String> {
    Err(NO.into())
}
pub(super) fn launch(_: &str) -> Result<(), String> {
    Err("opening an app by name is Windows-only; start it from the terminal".into())
}
pub(super) fn start(_: &str) -> Result<(), String> {
    Err("opening a file is Windows-only; tell the user where it lies".into())
}

pub(super) fn ask_to_close(_: isize) -> Result<String, String> {
    Err(NO.into())
}
pub(super) fn is_shown(_: isize) -> bool {
    false
}
pub(super) fn resize(_: isize, _: bool) -> Result<(), String> {
    Err(NO.into())
}
pub(super) fn is_sized(_: isize, _: bool) -> bool {
    false
}
