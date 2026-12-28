//! Run ffprobe and ffmpeg to look at a finished export.

use super::encoder::ffmpeg;
use super::ffmpeg_path::resolve_ffprobe;
use super::process::prepare;
use crate::domain::error::MediaError;
use crate::domain::export::LOCAL_ONLY;
use crate::domain::probe::{PROBE_ARGS, ProbeReport};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

/// Counting every frame of a long 4K file takes minutes; a stuck ffprobe takes
/// forever. 10 min is a deliberate change from the critic's 60 s ruling (lead
/// A-D review I3).
pub(crate) const PROBE_LIMIT: Duration = Duration::from_secs(600);

/// Counts and reads every frame of `file` with ffprobe.
pub async fn probe(file: &Path) -> Result<ProbeReport, MediaError> {
    let ffprobe = resolve_ffprobe()
        .ok_or_else(|| MediaError::Probe("ffprobe was not found beside ffmpeg".into()))?;
    let mut cmd = Command::new(ffprobe);
    cmd.args(PROBE_ARGS).arg(file).kill_on_drop(true);
    prepare(&mut cmd);
    let out = tokio::time::timeout(PROBE_LIMIT, cmd.output())
        .await
        .map_err(|_| {
            MediaError::Probe(format!(
                "ffprobe did not finish within {} s and was stopped",
                PROBE_LIMIT.as_secs()
            ))
        })?
        .map_err(|e| MediaError::Probe(format!("cannot run ffprobe: {e}")))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(MediaError::Probe(format!("ffprobe failed: {}", why.trim())));
    }
    ProbeReport::from_json(&String::from_utf8_lossy(&out.stdout))
}

/// Decodes one frame at `at_s` and says whether any pixel is fully transparent.
/// WebM keeps alpha in a side channel only libvpx's decoder reads, so it is
/// named explicitly before the input.
pub async fn sample_alpha(file: &Path, at_s: f64) -> Result<bool, MediaError> {
    let mut cmd = Command::new(ffmpeg()?);
    cmd.args(["-v", "error"]);
    if file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("webm"))
    {
        cmd.args(["-c:v", "libvpx-vp9"]);
    }
    cmd.args(["-ss", &format!("{at_s:.3}")])
        .args(LOCAL_ONLY)
        .arg("-i")
        .arg(file)
        .args([
            "-frames:v",
            "1",
            "-pix_fmt",
            "rgba",
            "-f",
            "image2pipe",
            "-c:v",
            "png",
            "-",
        ])
        .kill_on_drop(true);
    prepare(&mut cmd);
    let out = cmd
        .output()
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("cannot run ffmpeg: {e}")))?;
    if !out.status.success() || out.stdout.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(MediaError::Ffmpeg(format!(
            "no frame at {at_s}s: {}",
            why.trim()
        )));
    }
    let img = image::load_from_memory(&out.stdout)
        .map_err(|e| MediaError::Ffmpeg(format!("decoded frame is not a PNG: {e}")))?;
    Ok(img.to_rgba8().pixels().any(|p| p.0[3] == 0))
}
