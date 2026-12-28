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

/// The picture as a `data:` address, and what it shows, for the question.
pub(super) async fn of(film: &[u8]) -> Result<(String, String), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join("film");
    let write = tokio::fs::write(&path, film).await;
    write.map_err(|e| e.to_string())?;
    let seen = regent_media::infra::probe_run::probe(&path).await;
    let seen = seen.map_err(|e| e.to_string())?;
    let seconds = seen.frames as f64 / seen.fps.max(1.0);
    let sheet = dir.path().join("stills.jpg");
    let ffmpeg = regent_media::resolve_ffmpeg().ok_or_else(regent_media::install_hint)?;
    let mut run = tokio::process::Command::new(ffmpeg);
    run.args(arguments(&path, &sheet, seen.frames))
        .kill_on_drop(true);
    super::child::prep_tokio(&mut run);
    let ran = tokio::time::timeout(LIMIT, run.output()).await;
    let ran = ran.map_err(|_| "taking stills of the film took too long".to_owned())?;
    if !ran.is_ok_and(|out| out.status.success()) {
        return Err("no stills could be taken of the film".to_owned());
    }
    let bytes = tokio::fs::read(&sheet).await.map_err(|e| e.to_string())?;
    let picture = format!("data:image/jpeg;base64,{}", B64.encode(bytes));
    Ok((picture, describe(seconds)))
}

fn arguments(film: &Path, sheet: &Path, frames: u64) -> Vec<OsString> {
    let every = (frames / u64::from(ACROSS * DOWN)).max(1);
    let filter = format!(
        "select='not(mod(n-{},{every}))',scale=480:-2,tile={ACROSS}x{DOWN}",
        every / 2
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
fn describe(seconds: f64) -> String {
    let count = f64::from(ACROSS * DOWN);
    let times: Vec<String> = (0..ACROSS * DOWN)
        .map(|n| format!("{:.1}", (f64::from(n) + 0.5) * seconds / count))
        .collect();
    format!(
        "This picture is a sheet of {} stills from one film of {seconds:.1} seconds, {ACROSS} \
         across and {DOWN} down, in reading order. They are from these seconds: {}. A black place \
         at the end is none. Movement and sound can't be judged from it: say so if it matters.",
        ACROSS * DOWN,
        times.join(", ")
    )
}

#[cfg(test)]
#[path = "tests/video_stills.rs"]
mod tests;
