//! The local-webcam source for `camera_capture`: grab one frame with ffmpeg
//! (dshow / avfoundation / v4l2). Finding ffmpeg lives in `regent-media`.

use std::path::PathBuf;

const FFMPEG_TIMEOUT_SECS: u64 = 15;

/// One-frame webcam grab via ffmpeg, platform-native capture backends.
/// ponytail: shells out to ffmpeg instead of a webcam crate — no new deps,
/// and the live-call path (no ffmpeg needed) is the primary source.
pub(super) fn ffmpeg_capture(ffmpeg: &std::ffi::OsString) -> Result<PathBuf, String> {
    let out = std::env::temp_dir().join("regent-camera-frame.jpg");
    let _ = std::fs::remove_file(&out);
    let args: Vec<String> = if cfg!(target_os = "windows") {
        let device = first_dshow_video_device(ffmpeg)?;
        vec![
            "-f".into(),
            "dshow".into(),
            "-i".into(),
            format!("video={device}"),
        ]
    } else if cfg!(target_os = "macos") {
        vec!["-f".into(), "avfoundation".into(), "-i".into(), "0".into()]
    } else {
        vec![
            "-f".into(),
            "v4l2".into(),
            "-i".into(),
            "/dev/video0".into(),
        ]
    };
    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(&args)
        .args(["-frames:v", "1", "-t", &FFMPEG_TIMEOUT_SECS.to_string()])
        .arg(&out);
    let status = crate::infra::child::prep_std(&mut cmd)
        .output()
        .map_err(|e| format!("ffmpeg not runnable ({e})"))?;
    if !status.status.success() || !out.exists() {
        return Err(format!(
            "ffmpeg capture failed: {}",
            String::from_utf8_lossy(&status.stderr).trim()
        ));
    }
    Ok(out)
}

/// First DirectShow video device name (Windows), from ffmpeg's device list.
fn first_dshow_video_device(ffmpeg: &std::ffi::OsString) -> Result<String, String> {
    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.args([
        "-hide_banner",
        "-list_devices",
        "true",
        "-f",
        "dshow",
        "-i",
        "dummy",
    ]);
    let output = crate::infra::child::prep_std(&mut cmd)
        .output()
        .map_err(|e| format!("ffmpeg not runnable ({e})"))?;
    // Device list goes to stderr: `"Device Name" (video)` lines.
    let listing = String::from_utf8_lossy(&output.stderr);
    listing
        .lines()
        .filter(|l| l.contains("(video)"))
        .filter_map(|l| {
            let start = l.find('"')? + 1;
            let end = l[start..].find('"')? + start;
            Some(l[start..end].to_owned())
        })
        .next()
        .ok_or_else(|| "no webcam device found".into())
}
