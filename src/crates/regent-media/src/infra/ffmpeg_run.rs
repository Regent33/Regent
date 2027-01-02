//! One ffmpeg run to its end.

use super::encoder::ffmpeg;
use regent_kernel::helper::helper;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::Command;

/// Runs ffmpeg with `cwd` as its working folder (captions are read from there)
/// and gives back what it printed. Past `limit` it is stopped (dropping the
/// run kills the process).
pub(crate) async fn ffmpeg_run(
    args: &[String],
    cwd: &Path,
    limit: Duration,
) -> Result<Output, String> {
    let mut cmd = Command::from(helper(ffmpeg().map_err(|e| e.to_string())?));
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let out = tokio::time::timeout(limit, cmd.output())
        .await
        .map_err(|_| {
            format!(
                "did not finish within {} s and was stopped",
                limit.as_secs()
            )
        })?
        .map_err(|e| format!("cannot start ffmpeg: {e}"))?;
    if out.status.success() {
        return Ok(out);
    }
    let log = String::from_utf8_lossy(&out.stderr);
    let log = log.trim();
    let from = log.char_indices().rev().nth(599).map_or(0, |(i, _)| i);
    Err(format!("exited with {}: {}", out.status, &log[from..]))
}
