//! A film as one picture: stills spread evenly over it. Most models take a
//! picture and no film, and one on a ChatGPT plan is among them: Regent could
//! make a film there and never look at it (2026-12-28).

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

const ACROSS: u32 = 4;
const DOWN: u32 = 3;
const LIMIT: Duration = Duration::from_secs(90);

/// From which second to which: all of the film, or a part looked at closely.
pub(super) type Part = (Option<f64>, Option<f64>);

/// The picture as a `data:` address, and what it shows, for the question.
pub(super) async fn of(film: &[u8], part: Part) -> Result<(String, String), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join("film");
    let write = tokio::fs::write(&path, film).await;
    write.map_err(|e| e.to_string())?;
    let seen = regent_media::infra::probe_run::probe(&path).await;
    let seen = seen.map_err(|e| e.to_string())?;
    let fps = seen.fps.max(1.0);
    let picks = picks(part, seen.frames, fps);
    let sheet = dir.path().join("stills.jpg");
    let ffmpeg = regent_media::resolve_ffmpeg().ok_or_else(regent_media::install_hint)?;
    let mut run = tokio::process::Command::new(ffmpeg);
    run.args(arguments(&path, &sheet, &picks))
        .kill_on_drop(true);
    super::child::prep_tokio(&mut run);
    let ran = tokio::time::timeout(LIMIT, run.output()).await;
    let ran = ran.map_err(|_| "taking stills of the film took too long".to_owned())?;
    if !ran.is_ok_and(|out| out.status.success()) {
        return Err("no stills could be taken of the film".to_owned());
    }
    let bytes = tokio::fs::read(&sheet).await.map_err(|e| e.to_string())?;
    let picture = format!("data:image/jpeg;base64,{}", B64.encode(bytes));
    Ok((picture, describe(&picks, fps)))
}

/// Which frames become stills: evenly over the part, and always in the film.
/// A part shorter than 12 frames gives each of its frames once.
fn picks((from, to): Part, frames: u64, fps: f64) -> Vec<u64> {
    let at = |second: f64| ((second.max(0.0) * fps).round() as u64).min(frames);
    let from = from.map_or(0, at).min(frames.saturating_sub(1));
    let length = to.map_or(frames, at).max(from + 1) - from;
    let count = u64::from(ACROSS * DOWN).min(length);
    (0..count)
        .map(|n| from + (2 * n + 1) * length / (2 * count))
        .collect()
}

fn arguments(film: &Path, sheet: &Path, picks: &[u64]) -> Vec<OsString> {
    let these: Vec<String> = picks.iter().map(|n| format!("eq(n,{n})")).collect();
    let filter = format!(
        "select='{}',scale=480:-2,tile={ACROSS}x{DOWN}",
        these.join("+")
    );
    let plain = |s: &str| OsString::from(s);
    vec![
        plain("-nostdin"),
        plain("-v"),
        plain("error"),
        plain("-protocol_whitelist"),
        plain("file"),
        plain("-i"),
        film.into(),
        plain("-vf"),
        filter.into(),
        plain("-frames:v"),
        plain("1"),
        plain("-fps_mode"),
        plain("vfr"),
        plain("-q:v"),
        plain("3"),
        sheet.into(),
    ]
}

/// Which still is from when: a model that is told can say "at 7.5 s".
fn describe(picks: &[u64], fps: f64) -> String {
    let times: Vec<String> = picks
        .iter()
        .map(|n| format!("{:.2}", *n as f64 / fps))
        .collect();
    format!(
        "This picture is a sheet of {} stills from one film, {ACROSS} across and {DOWN} down, in \
         reading order. They are from these seconds: {}. A black place at the end is none. \
         Movement and sound can't be judged from it: say so if it matters.",
        times.len(),
        times.join(", ")
    )
}

#[cfg(test)]
#[path = "tests/video_stills.rs"]
mod tests;
