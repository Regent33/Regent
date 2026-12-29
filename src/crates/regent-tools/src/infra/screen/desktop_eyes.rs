//! The real `Eyes` for `point_at`: UI Automation, the cursor and screen
//! capture on Windows, and a model to ground a target in a screenshot: the
//! pointing route (config `speech.vision.point_provider`/`point_model`), which
//! is the vision route unless set.

use super::capture::{
    Frame, MonitorShot, capture_luma, capture_monitors, cursor_position, front_centre,
};
use super::point_at::{Eyes, PointAtTool, definition};
use super::read_text;
use super::share::share_marker;
use crate::application::catalog::ToolCatalog;
use crate::domain::entities::ToolContext;
use crate::domain::named::{Named, Sight};
use crate::domain::pointing::{Candidate, to_image};
use crate::domain::pressable::Thing;
use crate::domain::reading::Word;
use crate::infra::vision_analyze::{POINTING, VISION, ask_about, on_a_call};
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Screenshots wider than this lose grounding precision at the provider.
const MAX_WIDTH: u32 = 1366;
/// With the capture this ends inside a call's `READ_BUDGET` (`voice.rs`). The
/// call's own model took 3.1 to 5.3 s to place a thing (2026-12-23).
const CALL_PATIENCE: Duration = Duration::from_millis(5800);
/// The width of the frames that tell whether the screen is still changing.
/// Wide enough that a 20 px spinner in a 2560 px window still moves a few
/// pixels by more than the step (at 160 it averaged away).
pub(crate) const FRAME_WIDTH: u32 = 640;

pub struct DesktopEyes;

#[async_trait]
impl Eyes for DesktopEyes {
    async fn find(&self, target: &str) -> Vec<Candidate> {
        super::uia::find_named(target).await
    }

    async fn the_one(&self, name: &str) -> Sight<Named> {
        super::uia::the_one(name).await
    }

    fn cursor(&self) -> Option<(i32, i32)> {
        cursor_position()
    }

    fn front_point(&self) -> Option<(i32, i32)> {
        front_centre()
    }

    async fn capture(&self) -> Result<Vec<MonitorShot>, String> {
        self.capture_at(MAX_WIDTH).await
    }

    async fn capture_at(&self, max_width: u32) -> Result<Vec<MonitorShot>, String> {
        let start = Instant::now();
        let shots = tokio::task::spawn_blocking(move || capture_monitors(max_width))
            .await
            .map_err(|e| e.to_string())?;
        let took_ms = start.elapsed().as_millis();
        tracing::info!(took_ms, ok = shots.is_ok(), max_width, "screen captured");
        shots
    }

    async fn words(&self, screen: Option<u64>) -> Vec<Word> {
        off_the_screen(move || read_text::words(screen)).await
    }

    async fn front_words(&self) -> Vec<Word> {
        off_the_screen(read_text::in_front).await
    }

    async fn pressable(&self) -> Vec<Thing> {
        super::uia::pressable().await
    }

    async fn hide_popups(&self) -> Box<dyn Send> {
        Box::new(tokio::task::spawn_blocking(super::popups::hide).await.ok())
    }

    async fn frame(&self) -> Result<Frame, String> {
        tokio::task::spawn_blocking(|| capture_luma(FRAME_WIDTH))
            .await
            .map_err(|e| e.to_string())?
    }

    fn patience(&self) -> Duration {
        if on_a_call() {
            CALL_PATIENCE
        } else {
            Duration::from_secs(120)
        }
    }

    async fn read(&self, image: &str, question: &str, ctx: &ToolContext) -> Result<String, String> {
        ask_about(image, question, VISION, ctx).await
    }

    async fn ground(
        &self,
        shot: &MonitorShot,
        target: &str,
        name: Option<&str>,
        ctx: &ToolContext,
    ) -> Result<String, String> {
        // In the session's scratch area (inside `artifacts/`), which a jailed
        // session may read; removed again whatever happens.
        let dir = ctx.scratch_dir.clone().unwrap_or_else(std::env::temp_dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("point-{}.jpg", uuid::Uuid::new_v4().simple()));
        struct Remove(PathBuf);
        impl Drop for Remove {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        std::fs::write(&path, &shot.jpeg).map_err(|e| e.to_string())?;
        let _remove = Remove(path.clone());
        let image = (shot.width, shot.height);
        let pointer = cursor_position().and_then(|c| to_image(c, image, shot.bounds));
        let question = grounding_prompt(target, name, pointer, image);
        ask_about(&path.display().to_string(), &question, POINTING, ctx).await
    }
}

/// What this computer reads by itself; none where it can't.
async fn off_the_screen(
    read: impl FnOnce() -> Result<Vec<Word>, String> + Send + 'static,
) -> Vec<Word> {
    match tokio::task::spawn_blocking(read).await {
        Ok(Ok(words)) => words,
        Ok(Err(error)) => {
            tracing::debug!(%error, "the screen's text could not be read; vision will ground");
            Vec::new()
        }
        Err(_) => Vec::new(),
    }
}

/// What the vision model is asked: the image's own pixel space, and only a
/// `[POINT]` tag back (Clicky's format, MIT). Where their pointer is settles
/// which of two same-named things they mean (Word has two "Editing"s).
#[must_use]
pub fn grounding_prompt(
    target: &str,
    name: Option<&str>,
    pointer: Option<(u32, u32)>,
    (width, height): (u32, u32),
) -> String {
    let mut q = format!("Where is \"{target}\" in this screenshot?");
    if let Some(name) = name.filter(|n| *n != target) {
        q.push_str(&format!(" Its visible text is \"{name}\"."));
    }
    q.push_str(&format!(
        " The image is {width}x{height} pixels; (0,0) is its top-left corner, x grows to the \
         right and y grows down."
    ));
    if let Some((x, y)) = pointer {
        q.push_str(&format!(
            " Their mouse pointer is at ({x},{y}): if more than one thing matches, choose the \
             one nearest it."
        ));
    }
    q.push_str(
        " Answer with only [POINT:x,y:label] at the centre of that element, where label is its \
         visible name in one to three words, then [BOX:left,top,right,bottom] around it. If it \
         is text (a word, a sentence, a heading), also [TEXT:its words exactly as shown]. If it \
         is a line or an edge (a side of a shape), also [LINE:x1,y1,x2,y2] from one end to the \
         other. Or [POINT:none] if it is not visible.",
    );
    q
}

/// Registers `point_at`, gated on `$REGENT_HOME/voice/screen-share.on`, which
/// the voice server touches while Butler's Share screen is on.
pub fn register_point_tool(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(
        definition(),
        Arc::new(PointAtTool::new(Arc::new(DesktopEyes), share_marker())),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_grounding_prompt_names_the_target_and_the_image_space() {
        let prompt = super::grounding_prompt("the size box", Some("Font size"), None, (1366, 854));
        assert!(prompt.contains("\"the size box\"") && prompt.contains("text is \"Font size\""));
        assert!(prompt.contains("1366x854 pixels"));
        assert!(!prompt.contains("pointer"), "no pointer, no hint");
        let near =
            super::grounding_prompt("Editing", Some("Editing"), Some((1180, 47)), (1366, 854));
        assert!(near.contains("pointer is at (1180,47)") && !near.contains("visible text is"));
        assert!(prompt.contains("[POINT:x,y:label]") && prompt.contains("[POINT:none]"));
        assert!(prompt.contains("[BOX:left,top,right,bottom]"));
        assert!(prompt.contains("[LINE:x1,y1,x2,y2]") && prompt.contains("[TEXT:its words"));
        assert!(!prompt.contains("  "), "no holes in the prompt: {prompt}");
    }
}
