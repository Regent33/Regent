//! Writing by hand needs a handwriting font: Windows only for now.

use crate::domain::strokes::Ink;

pub(super) fn ink(_: &str) -> Option<Ink> {
    None
}
