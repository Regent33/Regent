//! A look through the backend's own screenshot, in its own pixels: for a
//! backend that isn't the native one, and where there is no native capture.

use super::look::{Glance, reading, sized};
use super::points::{map_points, whole};
use super::scratch::{READ_LIMIT, for_reading, into_scratch, within};
use super::{Action, ComputerUseTool, screen_question, vision_succeeded};
use crate::domain::entities::ToolContext;
use crate::infra::screen::point_at::Eyes;
use serde_json::{Value, json};

impl ComputerUseTool {
    /// The backend's own screenshot, read: the fallback when the native
    /// capture fails.
    pub(super) async fn read_backend_shot(
        &self,
        args: &Value,
        ctx: &ToolContext,
        result: &mut Value,
    ) {
        let Some(path) = result["image_path"].as_str().map(str::to_owned) else {
            return;
        };
        let read = read_shot(self.eyes.as_ref(), &path, screen_question(args), ctx).await;
        let vision = reading(read);
        result["ok"] = json!(vision_succeeded(&vision));
        result["vision"] = vision;
    }

    /// A look through the backend's own screenshot, in its own pixels.
    pub(super) async fn backend_glance(
        &self,
        question: &str,
        ctx: &ToolContext,
    ) -> Result<Glance, String> {
        let out = self
            .backend
            .act(&Action::Screenshot)
            .await
            .map_err(|e| e.to_string())?;
        let path = out
            .image_path
            .map(|path| into_scratch(&path, ctx))
            .ok_or("the backend returned no screenshot")?;
        let read = read_shot(self.eyes.as_ref(), &path, question, ctx).await;
        Ok(Glance {
            path,
            read,
            screen: (1, 1),
        })
    }
}

/// A backend's screenshot, read. The read copy may be smaller than the shot,
/// and the shot is what clicks are made in, so points are taken back to its
/// pixels. Sizes come from the files' headers; without them it is read as
/// before. The copy is deleted once read: it is a screen's contents.
pub(super) async fn read_shot(
    eyes: &dyn Eyes,
    path: &str,
    question: &str,
    ctx: &ToolContext,
) -> Result<String, String> {
    let shot = path.to_owned();
    let (read, sizes) = tokio::task::spawn_blocking(move || {
        let read = for_reading(&shot);
        let sizes = image::image_dimensions(&shot)
            .ok()
            .zip(image::image_dimensions(&read).ok());
        (read, sizes)
    })
    .await
    .unwrap_or((path.to_owned(), None));
    let asked = sizes.map_or_else(|| question.to_owned(), |(_, seen)| sized(question, seen));
    let text = within(eyes.read(&read, &asked, ctx), READ_LIMIT).await;
    if read != path {
        let _ = std::fs::remove_file(&read);
    }
    match sizes {
        Some((full, seen)) => text.map(|text| map_points(&text, seen, whole(full))),
        None => text,
    }
}

#[cfg(test)]
#[path = "tests/backend_shot.rs"]
mod backend_shot_tests;
