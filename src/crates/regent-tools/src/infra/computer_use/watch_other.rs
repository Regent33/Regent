//! Nothing is held down by this program off Windows.

use super::plan::Event;

pub(super) struct Watch;
impl Watch {
    pub(super) fn over(_: &[Event]) -> Self {
        Self
    }
}
