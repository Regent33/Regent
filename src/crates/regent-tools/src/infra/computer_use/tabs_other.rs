//! Tabs are found and switched through Windows UI Automation only.

const NO: &str = "tabs are handled on Windows only, for now";

pub(super) async fn list(_: i64) -> Result<String, String> {
    Err(NO.into())
}
pub(super) async fn select(_: i64, _: &str) -> Result<String, String> {
    Err(NO.into())
}
pub(super) async fn close(_: i64, _: &str) -> Result<String, String> {
    Err(NO.into())
}
pub(super) async fn close_them_all(_: isize) {}
