//! What can be pressed in the window in front, by its real names, beside
//! every look. A name aims exactly where a guess from a picture may not.

use super::ComputerUseTool;
use crate::domain::entities::ToolContext;
use crate::domain::pressable::{Thing, told};
use crate::infra::screen::point_at::Eyes;
use serde_json::{Value, json};

/// Paint's whole ribbon is 700 characters.
const MOST: usize = 1500;

pub(in crate::infra) async fn can_press(eyes: &dyn Eyes) -> Vec<Thing> {
    eyes.pressable().await
}

/// In words, with places as the model sees them.
pub(in crate::infra) fn names(mut things: Vec<Thing>, ctx: &ToolContext) -> Option<String> {
    let each = things.iter().filter(|thing| !thing.group);
    ctx.outside()
        .names(each.map(|thing| thing.name.clone()).collect());
    if let Some(view) = ctx.outside().view() {
        for thing in &mut things {
            thing.rect = view.in_picture(thing.rect);
        }
    }
    told(&things, MOST)
}

impl ComputerUseTool {
    /// The names, where a `target` can be found by them.
    pub(super) async fn names(&self, ctx: &ToolContext) -> Option<String> {
        if !self.backend.native_pixels() {
            return None;
        }
        names(can_press(self.eyes.as_ref()).await, ctx)
    }
}

/// Left out when there are none: nothing is no news.
pub(super) fn with_names(result: &mut Value, names: Option<String>) {
    if let Some(names) = names {
        result["can_press"] = json!(names);
    }
}
