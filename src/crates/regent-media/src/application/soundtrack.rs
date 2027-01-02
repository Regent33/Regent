//! A film's sound before its picture: every track mixed into one file, and
//! the master that makes it as loud as it should be.

use super::hearing::mastered;
use super::output::step_limit;
use crate::domain::audio_mix::{audio_graph, input_args};
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use crate::domain::export::ExportFormat;
use crate::domain::loudness::{Master, TARGET};
use crate::infra::ffmpeg_run::ffmpeg_run;
use std::path::{Path, PathBuf};

/// `comp`'s tracks as one file in `dir`, exactly as long as the film, and how
/// it is mastered for `fmt`. `None` without sound. Their files are usable paths by now.
pub(super) async fn mixed(
    comp: &Composition,
    fmt: ExportFormat,
    dir: &Path,
) -> Result<Option<(PathBuf, Master)>, MediaError> {
    let Some(codec) = fmt.audio_codec().filter(|_| !comp.audio.is_empty()) else {
        return Ok(None);
    };
    let secs = f64::from(comp.frames()) / f64::from(comp.fps.unwrap_or(30));
    let mix = dir.join("mix.wav");
    let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-n"]
        .map(String::from)
        .into();
    comp.audio.iter().for_each(|t| args.extend(input_args(t)));
    args.extend(["-filter_complex".into(), audio_graph(&comp.audio, secs)]);
    // Floating point: tracks added together may pass full scale here.
    args.extend(
        "-map [aout] -ar 48000 -c:a pcm_f32le"
            .split(' ')
            .map(String::from),
    );
    args.push(mix.to_string_lossy().into_owned());
    ffmpeg_run(&args, dir, step_limit(secs))
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("the sound could not be mixed: {e}")))?;
    let master = mastered(&mix, TARGET, secs, codec).await?;
    Ok(Some((mix, master)))
}

#[cfg(test)]
#[path = "tests/soundtrack.rs"]
mod tests;
