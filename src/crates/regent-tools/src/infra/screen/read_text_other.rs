//! Reading the screen's text needs the reader built into Windows.

use crate::domain::reading::Word;

pub(super) fn in_front() -> Result<Vec<Word>, String> {
    words(None)
}
pub(super) fn words(_: Option<u64>) -> Result<Vec<Word>, String> {
    Err("reading the screen's text is Windows-only for now".into())
}
