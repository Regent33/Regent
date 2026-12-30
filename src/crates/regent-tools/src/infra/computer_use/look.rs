//! After an action the tool settles, then looks: one call = act + see. Also
//! the screenshot action's own look, so both read a picture of the same kind.

use super::names::with_names;
use super::points::screen_points;
use super::scratch::{prune, shots_dir};
use super::settle::{CAP, EVERY, STILL, settle};
use super::{ComputerUseTool, screen_question, vision_succeeded};
use crate::domain::entities::ToolContext;
use crate::domain::reading::as_text;
use crate::infra::screen::{capture::MonitorShot, point_at::Eyes, screen_shared};
use regent_kernel::tool_error_json;
use serde_json::{Value, json};

/// The widest picture vision reads: 2560 px took up to 10 s to describe, the
/// same shot at 1600 px about 5 (measured 2026-10-20).
const READ_WIDTH: u32 = 1600;

/// What to ask about the screen after an action, when the caller asked nothing.
const AFTER: &str = "This is the screen just after an action. Describe what is in front: the app \
                     and window, any dialog or spinner, and transcribe the text that matters \
                     exactly.";

/// One look: the picture, kept in the session's scratch area, and what vision
/// made of it.
pub(super) struct Glance {
    pub(super) path: String,
    pub(super) read: Result<String, String>,
    /// Which monitor it was, of how many.
    pub(super) screen: (u32, usize),
}

/// Which monitor to look at.
enum Which {
    /// The one with the window in front.
    Front,
    /// The one the user's mouse is on.
    Cursor,
    Numbered(u64),
}

/// The screen to read: the one holding the window in front when asked for it
/// (`front`, as the settle wait watches), else the cursor's, else any.
fn pick(shots: &[MonitorShot], front: Option<(i32, i32)>) -> Option<&MonitorShot> {
    let holds = |s: &&MonitorShot, (x, y): (i32, i32)| {
        let b = s.bounds;
        x >= b.x && x < b.x + b.width && y >= b.y && y < b.y + b.height
    };
    front
        .and_then(|at| shots.iter().find(|s| holds(s, at)))
        .or_else(|| shots.iter().find(|s| s.is_cursor_screen))
        .or(shots.first())
}

/// A screen at up to [`READ_WIDTH`], saved where a jailed session may read it, then read.
/// `Err` only when the screen could not be captured or saved.
async fn see(
    eyes: &dyn Eyes,
    question: &str,
    ctx: &ToolContext,
    which: Which,
) -> Result<Glance, String> {
    let shots = eyes.capture_at(READ_WIDTH).await?;
    let shot = match which {
        Which::Front => pick(&shots, eyes.front_point()),
        Which::Cursor => pick(&shots, None),
        Which::Numbered(n) => shots.iter().find(|s| u64::from(s.index) == n),
    };
    let shot = shot.ok_or_else(|| format!("no such screen: there are {}", shots.len()))?;
    let dir = ctx.scratch_dir.clone().unwrap_or_else(shots_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!(
        "computer-use-{}.jpg",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::write(&path, &shot.jpeg).map_err(|e| e.to_string())?;
    prune(&dir);
    let path = path.display().to_string();
    // The picture is smaller than the screen: say how much, and take any
    // position it gives back to screen pixels, where a click is made.
    let question = sized(question, (shot.width, shot.height));
    let read = eyes
        .read(&path, &question, ctx)
        .await
        .map(|text| screen_points(&text, shot, ctx.outside().view()));
    Ok(Glance {
        path,
        read,
        screen: (shot.index, shots.len()),
    })
}

/// `question`, told the size of the picture it is asked about and how to
/// write a position in it.
pub(super) fn sized(question: &str, (width, height): (u32, u32)) -> String {
    format!(
        "{question} The image is {width}x{height} pixels. If you give a position, write it as \
         [POINT:x,y:label] in this image's pixels."
    )
}

/// How vision's answer is shaped in a result: what `vision_analyze` returns.
pub(super) fn reading(read: Result<String, String>) -> Value {
    match read {
        Ok(analysis) => json!({"success": true, "analysis": analysis}),
        Err(error) => json!({"error": error}),
    }
}

/// Fewer words than this and the window is mostly a picture.
const FEW_WORDS: usize = 4;
/// More text than this is a page to read, not what an action left behind.
const MAX_TEXT: usize = 2500;

impl ComputerUseTool {
    /// What the window in front says now, read by this computer: a fifth of a
    /// second, where a picture model takes 2 to 5. `None`: it takes a picture.
    async fn read_here(&self, eyes: &dyn Eyes) -> Option<String> {
        if !self.backend.native_pixels() {
            return None;
        }
        let words = eyes.front_words().await;
        if words.len() < FEW_WORDS {
            return None;
        }
        let app = self.front.process().unwrap_or_default();
        let title = self.front.title(self.front.window());
        let text = as_text(&words, MAX_TEXT);
        Some(format!(
            "In front: {app}, {title:?}. The text in that window, read by this computer (for \
             what else a picture shows, take a screenshot with a question):\n{text}"
        ))
    }

    /// The screenshot action through the native capture, answered in full.
    /// `None` when the screen can't be captured that way (not Windows, no
    /// display): the backend then takes the shot.
    pub(super) async fn native_screenshot(
        &self,
        args: &Value,
        ctx: &ToolContext,
    ) -> Option<String> {
        if !self.backend.native_pixels() {
            return None;
        }
        let asked = args["screen"].as_u64();
        let which = asked.map_or(Which::Cursor, Which::Numbered);
        let see = see(self.eyes.as_ref(), screen_question(args), ctx, which);
        let (glance, names) = tokio::join!(see, self.names(ctx));
        let glance = match glance {
            Ok(glance) => glance,
            // The backend's own shot would be of another screen than the one asked for.
            Err(why) if asked.is_some() => return Some(tool_error_json(why)),
            Err(_) => return None,
        };
        let vision = reading(glance.read);
        let (screen, of) = glance.screen;
        let note = match (asked, of) {
            (_, 1) => "the only screen".to_owned(),
            (Some(_), _) => format!("screen {screen} of {of}"),
            (None, _) => format!(
                "screen {screen} of {of}, the one the cursor is on; pass screen for another"
            ),
        };
        let mut result = json!({
            "ok": vision_succeeded(&vision),
            "action": "screenshot",
            "note": note,
            "image_path": glance.path,
            "vision": vision,
        });
        with_names(&mut result, names);
        Some(result.to_string())
    }

    /// Waits for the screen to settle, reads it as it now is and adds both to
    /// `result`. While the owner shares their screen no picture is taken unless
    /// there is a question: what this computer reads by itself has to do.
    /// A failed look never fails the action: it adds `look_error`.
    pub(super) async fn look(&self, args: &Value, ctx: &ToolContext, result: &mut Value) {
        let eyes = self.eyes.as_ref();
        let settled = settle(|| eyes.frame(), STILL, CAP, EVERY).await;
        result["settled"] = json!(settled.settled);
        result["waited_ms"] = json!(settled.waited_ms);
        let asked = args["question"].as_str().map(str::trim);
        let asked = asked.filter(|q| !q.is_empty());
        let read = async {
            match asked {
                None => self.read_here(eyes).await,
                Some(_) => None,
            }
        };
        let (text, names) = tokio::join!(read, self.names(ctx));
        with_names(result, names);
        if let Some(text) = text {
            result["vision"] = reading(Ok(text));
            return;
        }
        if asked.is_none() && self.share_marker.as_deref().is_some_and(screen_shared) {
            return;
        }
        let question = asked.unwrap_or(AFTER);
        // The native capture shares the click's pixels on the PowerShell
        // backend only; any other backend (CUA) is looked at through its own
        // screenshot, and so is every backend where the native capture does
        // not exist (off Windows).
        let native = if self.backend.native_pixels() {
            see(eyes, question, ctx, Which::Front).await
        } else {
            Err("this backend takes its own screenshots".to_owned())
        };
        let seen = match native {
            Ok(glance) => Ok(glance),
            Err(native_error) => match self.backend_glance(question, ctx).await {
                Ok(glance) => Ok(glance),
                // The native error is the real reason when that was the way in.
                Err(_) if self.backend.native_pixels() => Err(native_error),
                Err(error) => Err(error),
            },
        };
        match seen {
            Ok(Glance { path, read, .. }) => {
                result["image_path"] = json!(path);
                match read {
                    Ok(_) => result["vision"] = reading(read),
                    Err(error) => result["look_error"] = json!(error),
                }
            }
            Err(error) => result["look_error"] = json!(error),
        }
    }
}

#[cfg(test)]
#[path = "tests/look_more.rs"]
mod more_tests;
#[cfg(test)]
#[path = "tests/look.rs"]
mod tests;
