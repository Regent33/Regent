//! The volume and the brightness are set on Windows only, for now.

use super::Device;
use crate::domain::levels::{Change, Level};
use async_trait::async_trait;

struct Nothing;

#[async_trait]
impl Device for Nothing {
    async fn turn(&self, _: Change) -> Result<(Level, Level), String> {
        Err("the volume is set on Windows only, for now; use the volume keys".into())
    }
}

pub(super) fn speakers() -> Box<dyn Device> {
    Box::new(Nothing)
}
pub(super) async fn screens() -> Vec<Box<dyn Device>> {
    Vec::new()
}
