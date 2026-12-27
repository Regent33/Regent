//! What can be pressed in the window in front, by its real names, beside
//! every look. A name aims exactly where a guess from a picture may not.

use super::ComputerUseTool;
use crate::domain::pressable::told;
use crate::infra::screen::point_at::Eyes;
use serde_json::{Value, json};

/// Paint's whole ribbon is 700 characters.
const MOST: usize = 1500;

pub(in crate::infra) async fn can_press(eyes: &dyn Eyes) -> Option<String> {
    told(&eyes.pressable().await, MOST)
}

impl ComputerUseTool {
    /// The names, where a `target` can be found by them.
    pub(super) async fn names(&self) -> Option<String> {
        if !self.backend.native_pixels() {
            return None;
        }
        can_press(self.eyes.as_ref()).await
    }
}

/// Left out when there are none: nothing is no news.
pub(super) fn with_names(result: &mut Value, names: Option<String>) {
    if let Some(names) = names {
        result["can_press"] = json!(names);
    }
}
