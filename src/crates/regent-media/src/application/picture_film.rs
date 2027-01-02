//! The first step of an edit whose input is a folder of numbered pictures.

use super::output::step_limit;
use crate::domain::edit::Target;
use crate::domain::error::MediaError;
use crate::domain::picture_row::{picture_row, row_args};
use crate::infra::ffmpeg_run::ffmpeg_run;
use crate::infra::probe_run::probe;
use std::path::Path;

/// The pictures in `dir` as the film `out`, `fps` of them a second.
pub(super) async fn film(
    dir: &Path,
    fps: u32,
    out: &Path,
    t: &Target<'_>,
) -> Result<(), MediaError> {
    // A link could show a picture from outside the session's folders.
    let names: Vec<String> = std::fs::read_dir(dir)?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    let row = picture_row(&names)?;
    let first = dir.join(&row.first_name);
    let size = image::image_dimensions(&first)
        .map_err(|e| MediaError::Invalid(format!("{} is no picture: {e}", first.display())))?;
    let args = row_args(&row, dir, size, fps, out, t)?;
    let limit = step_limit(row.count as f64 / f64::from(fps));
    let folder = out.parent().unwrap_or(dir);
    ffmpeg_run(&args, folder, limit)
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("step 1 (pictures): {e}")))?;
    // ffmpeg leaves out a picture it can't read, half-written by a crash.
    let made = probe(out).await?.frames;
    if made != row.count {
        return Err(MediaError::Ffmpeg(format!(
            "{} of {} pictures could not be read; render those again",
            row.count.saturating_sub(made),
            row.count
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/picture_film.rs"]
mod tests;
