//! Listens to a finished file: one ffmpeg run measures its level and silences
//! (and, for a film, finds its hard cuts), another gives the samples in which
//! the starts of sounds are looked for.

use super::output::step_limit;
use crate::domain::error::MediaError;
use crate::domain::export::LOCAL_ONLY;
use crate::domain::hearing::{FilmSound, Heard, RATE, cuts, film_sound, heard, starts};
use crate::domain::loudness::{Level, METER, Master, level};
use crate::infra::ffmpeg_run::ffmpeg_run;
use std::path::Path;
use std::process::Output;
use std::time::Duration;

/// Nothing under -50 dB for half a second: silence.
const SILENCE: &str = "silencedetect=noise=-50dB:d=0.5";
/// A cut: the picture changes by 4% of its brightness from one frame to the
/// next. Words alone on the same ground are about that much.
const CUT: &str = "scale=320:-2,scdet=threshold=4";
/// Two are enough for music; white noise took three.
const TRIES: usize = 4;

/// ffmpeg on `file` with `args` after it; what it prints is the answer.
async fn listen(file: &Path, args: &[&str], limit: Duration) -> Result<Output, MediaError> {
    let before = ["-hide_banner", "-nostats"].into_iter().chain(LOCAL_ONLY);
    let mut all: Vec<String> = before.map(String::from).collect();
    all.extend(["-i".into(), file.to_string_lossy().into_owned()]);
    all.extend(args.iter().map(|a| (*a).to_owned()));
    ffmpeg_run(&all, file.parent().unwrap_or(Path::new(".")), limit)
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("the sound could not be measured: {e}")))
}

/// The level of `file`'s sound after `filters`, and ffmpeg's log.
async fn measured(
    file: &Path,
    filters: &str,
    limit: Duration,
) -> Result<(Level, String), MediaError> {
    let args = ["-filter_complex", filters, "-f", "null", "-"];
    let out = listen(file, &args, limit).await?;
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    let level = level(&log).ok_or_else(|| MediaError::Ffmpeg("no level in ffmpeg's log".into()))?;
    Ok((level, log))
}

/// How `file` (`secs` long) gets to `target` LUFS once `codec` has encoded it.
/// Tried out on the sound alone, which takes a moment, and measured each time:
/// what is measured is what the finished film will have.
pub(super) async fn mastered(
    file: &Path,
    target: f64,
    secs: f64,
    codec: &str,
) -> Result<Master, MediaError> {
    let limit = step_limit(secs);
    let (mix, _) = measured(file, &format!("[0:a:0]{METER}"), limit).await?;
    let Some(mut master) = Master::first(mix, target) else {
        return Ok(Master::default());
    };
    let dir = tempfile::tempdir()?;
    for n in 0..TRIES {
        let trial = dir.path().join(format!("{n}.mkv"));
        let name = trial.to_string_lossy();
        let filters = master.filters();
        let args = ["-map", "0:a:0", "-af", &filters, "-c:a", codec, &name];
        listen(file, &args, limit).await?;
        let (after, _) = measured(&trial, &format!("[0:a:0]{METER}"), limit).await?;
        match master.corrected(mix, after, target) {
            Some(next) => master = next,
            None => break,
        }
    }
    Ok(master)
}

/// The level and the silences of a film with sound, `length` seconds long;
/// sound that stops before the picture leaves a silence.
pub async fn hear(file: &Path, length: f64) -> Result<Heard, MediaError> {
    let filters = format!("[0:a:0]apad=whole_dur={length},{METER},{SILENCE}");
    let (level, log) = measured(file, &filters, step_limit(length)).await?;
    Ok(heard(level, &log, length))
}

/// [`hear`] for a film Regent made, with its hard cuts and what is wrong.
pub async fn hear_film(file: &Path, length: f64) -> Result<FilmSound, MediaError> {
    let limit = step_limit(length);
    let filters = format!("[0:a:0]apad=whole_dur={length},{METER},{SILENCE};[0:v:0]{CUT}");
    let (level, log) = measured(file, &filters, limit).await?;
    let rate = RATE.to_string();
    let args = [
        "-map", "0:a:0", "-ac", "1", "-ar", &rate, "-f", "f32le", "-",
    ];
    let raw = listen(file, &args, limit).await?.stdout;
    let samples: Vec<f32> = (raw.as_chunks::<4>().0.iter())
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    Ok(film_sound(
        heard(level, &log, length),
        &cuts(&log),
        &starts(&samples),
    ))
}
