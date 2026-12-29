//! `point_at`: Butler Point's tool. Finds the control the owner asked about
//! and returns where to fly the pointer. UI Automation (exact, for a control
//! with a name) and one look by the vision model (anything on screen) run side
//! by side, and vision referees: a named element's exact rectangle is used
//! where vision lands on it. Only while the owner shares the screen.

use super::capture::{Frame, MonitorShot};
use super::follow;
use super::locate::locate;
use super::point_answer::point;
use super::share::screen_shared;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::domain::named::{Named, Sight};
use crate::domain::pointing::{Candidate, quoted};
use crate::domain::pressable::Thing;
use crate::domain::reading::Word;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// How the tool sees: UI Automation, the cursor, screenshots, a vision model.
#[async_trait]
pub trait Eyes: Send + Sync {
    async fn find(&self, name: &str) -> Vec<Candidate>;
    /// The one thing called `name` in the window in front, when there is no
    /// doubt about it: no picture is needed then.
    async fn the_one(&self, _name: &str) -> Sight<Named> {
        Sight::Nothing
    }
    fn cursor(&self) -> Option<(i32, i32)>;
    async fn capture(&self) -> Result<Vec<MonitorShot>, String>;
    /// `capture` at a width of the caller's choosing: reading a screen wants
    /// more pixels than pointing at it does.
    async fn capture_at(&self, _max_width: u32) -> Result<Vec<MonitorShot>, String> {
        self.capture().await
    }
    /// The middle of the window in front, in screen pixels: which monitor is
    /// being worked on. `None` when there is none or it can't be told.
    fn front_point(&self) -> Option<(i32, i32)> {
        None
    }
    /// How long `ground` may take before the exact names and words found by the
    /// computer itself have to do.
    fn patience(&self) -> Duration {
        Duration::from_secs(120)
    }
    /// The words on the screen the cursor is on (or `screen`), read by the
    /// computer itself; none where it can't. Regent's own windows are left out.
    async fn words(&self, _screen: Option<u64>) -> Vec<Word> {
        Vec::new()
    }
    /// The words in the window in front, and in no other.
    async fn front_words(&self) -> Vec<Word> {
        let mut words = self.words(None).await;
        words.retain(|w| w.front);
        words
    }
    /// What can be pressed in the window in front, by the names Windows gives.
    async fn pressable(&self) -> Vec<Thing> {
        Vec::new()
    }
    /// Keeps Regent's own cursor and pop-ups out of `frame` until it is
    /// dropped: they move over the window that is looked at.
    async fn hide_popups(&self) -> Box<dyn Send> {
        Box::new(())
    }
    /// A small greyscale picture of the window in front, to tell whether it
    /// is still changing.
    async fn frame(&self) -> Result<Frame, String> {
        Err("no frame source".into())
    }
    /// The vision model's reading of an image file, as configured for screens.
    async fn read(
        &self,
        _image: &str,
        _question: &str,
        _ctx: &ToolContext,
    ) -> Result<String, String> {
        Err("no vision route".into())
    }
    /// The vision model's reply about where `target` is in `shot`; `name` is
    /// its visible text, when it has some.
    async fn ground(
        &self,
        shot: &MonitorShot,
        target: &str,
        name: Option<&str>,
        ctx: &ToolContext,
    ) -> Result<String, String>;
}

pub struct PointAtTool {
    eyes: Arc<dyn Eyes>,
    share_marker: Option<PathBuf>,
}

impl PointAtTool {
    #[must_use]
    pub fn new(eyes: Arc<dyn Eyes>, share_marker: Option<PathBuf>) -> Self {
        Self { eyes, share_marker }
    }

    fn sharing(&self) -> bool {
        self.share_marker.as_deref().is_some_and(screen_shared)
    }
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "point_at".into(),
        description: "Point at something on the owner's shared screen. A pointer flies to it, and `mark` also circles, boxes or underlines it there. Give `name` whenever it shows text, and put your spoken answer in `say`. Never read coordinates aloud."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "target": {"type": "string", "description": "What it is and where (\"the Layout tab in the ribbon\", \"the triangle's longest side\")."},
                "name": {"type": "string", "description": "Its visible text exactly as shown (\"Layout\"), when it has some."},
                "say": {"type": "string", "description": "What you'd say about it, spoken as its mark appears (\"That's the Layout tab, up top: click it, then Orientation.\"). Once every point lands, this is the whole answer."},
                "screen": {"type": "integer", "description": "Monitor number, if not the one the cursor is on."},
                "mark": {"type": "string", "enum": ["arrow", "circle", "box", "underline"], "description": "Drawn on their screen around it; default arrow. A line (a shape's side) is traced."},
                "note": {"type": "string", "description": "A few words to write beside it (\"Click here first\"). Notes on several points are numbered and stay up together."},
                "wait": {"type": "boolean", "description": "A step they do themselves: the next point_at of this answer waits until they've clicked this one."}
            },
            "required": ["target", "say"]
        }),
        toolset: "screen".into(),
    }
}

#[async_trait]
impl ToolExecutor for PointAtTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if ctx.is_untrusted() {
            return Ok(tool_error_json(
                "the screen is never shared with a chat-platform session",
            ));
        }
        let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::trim);
        let Some(target) = text("target").filter(|t| !t.is_empty()) else {
            return Ok(tool_error_json("missing required parameter: target"));
        };
        if let Some(not_yet) = follow::held(ctx).await {
            return Ok(not_yet);
        }
        if !self.sharing() {
            return Ok(tool_error_json(
                "the screen is not shared: ask the owner to turn on Share screen in Butler, then \
                 try again",
            ));
        }
        // Anything else is the plain arrow: the mark is drawn, never run.
        let mark = text("mark")
            .filter(|m| ["circle", "box", "underline"].contains(m))
            .unwrap_or("arrow");
        let name = text("name")
            .filter(|n| !n.is_empty())
            .or_else(|| quoted(target));
        let screen = args.get("screen").and_then(Value::as_u64);
        let found = locate(self.eyes.as_ref(), target, name, screen, ctx).await;
        let wait = ctx.steps().is_some() && args["wait"].as_bool() == Some(true);
        if let Some(steps) = ctx.steps() {
            let step = found.as_ref().ok().filter(|_| wait);
            steps.follow(step.map(|found| follow::step(found, target)));
        }
        Ok(match found {
            Ok(found) => point(&found, target, mark, text("note").unwrap_or_default(), wait),
            Err(error) => tool_error_json(error),
        })
    }
}

#[cfg(test)]
#[path = "tests/point_at.rs"]
mod tests;
