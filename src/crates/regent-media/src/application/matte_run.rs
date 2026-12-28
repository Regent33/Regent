//! The `matte` step: ffmpeg decodes RGB frames into pipes, the model adds
//! the subject's alpha, and ffmpeg encodes RGBA (or, over a clean plate,
//! opaque RGB) with the input's sound mapped across. The frame loop is in
//! `matte_pipe.rs`; blocking work runs off the async runtime.

use super::matte_pipe::{Model, pipe, rate_of};
use super::output::step_limit;
use crate::domain::error::MediaError;
use crate::domain::export::{ExportFormat, LOCAL_ONLY};
use crate::domain::export_video::video_options;
use crate::domain::matte::{Keep, check_size, model_size};
use crate::domain::probe::ProbeReport;
use crate::infra::encoder::{encoders, ffmpeg};
use crate::infra::matte::Matter;
use crate::infra::probe_run::probe;
use std::path::{Path, PathBuf};

/// One `matte` op, checked: what to keep and whether a plate fills the hole.
pub struct MatteJob {
    pub keep: Keep,
    pub clean_plate: bool,
    pub model: PathBuf,
}

fn invalid(m: &str) -> MediaError {
    MediaError::Invalid(m.into())
}

/// Refuses what can't work before anything runs.
pub fn check(job: &MatteJob, fmt: ExportFormat) -> Result<(), MediaError> {
    if job.clean_plate && job.keep == Keep::Subject {
        return Err(invalid(
            "clean_plate fills a removed subject; use it with keep: background",
        ));
    }
    match fmt {
        ExportFormat::Mov | ExportFormat::Webm => Ok(()),
        ExportFormat::Mp4(_) if job.clean_plate => Ok(()),
        _ => Err(invalid(
            "matte makes see-through pixels, which this format would drop; set format to mov or \
             webm (or, keeping the background of a locked-off shot, use clean_plate for an mp4)",
        )),
    }
}

/// Cuts `input` out into `out` with the model.
pub async fn run_matte(
    input: &Path,
    out: &Path,
    job: &MatteJob,
    fmt: ExportFormat,
) -> Result<(), MediaError> {
    check(job, fmt)?;
    let p = probe(input).await?;
    check_size(p.width, p.height)?;
    let models = models(&job.model, model_size(p.width, p.height))?;
    let plate = match job.clean_plate {
        true => Some(clean_plate(input, &p).await?),
        false => None,
    };
    let keep = job.keep;
    let args = encode_args(input, out, &p, fmt, plate.is_some()).await?;
    let (input, limit) = (input.to_path_buf(), step_limit(p.duration_s() * 10.0));
    tokio::task::spawn_blocking(move || pipe(&input, &p, args, keep, plate, models, limit))
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("the cut-out stopped: {e}")))??;
    let made = probe(out).await?;
    if !job.clean_plate && !made.alpha {
        return Err(MediaError::Probe(
            "the cut-out came out without alpha".into(),
        ));
    }
    Ok(())
}

/// Several copies of the model, each on a share of the cores: one copy on
/// every core runs a frame in about 230 ms (10 s of 1080p30 is 69 s), and
/// adding threads to it stops paying long before 24 (critic I8).
fn models(file: &Path, (mw, mh): (u32, u32)) -> Result<Vec<Model>, MediaError> {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    // Measured on 24 threads: 3 copies of 8 cut 10 s of 1080p30 in 56 s, 4 of
    // 6 in 57, 2 of 12 in 68, one of 24 in 79.
    let copies = (cores / 8).clamp(1, 4);
    let threads = cores / copies;
    (0..copies)
        .map(|_| {
            let mut matter = Matter::open(file, threads)?;
            Ok(Box::new(move |rgb: &[u8]| matter.alpha(rgb, mw, mh)) as Model)
        })
        .collect()
}

/// The encoder's command line: raw frames on stdin at the decodes' rate,
/// the input's sound across.
pub(crate) async fn encode_args(
    input: &Path,
    out: &Path,
    p: &ProbeReport,
    fmt: ExportFormat,
    opaque: bool,
) -> Result<Vec<String>, MediaError> {
    let fps = p.fps.round().clamp(1.0, 60.0) as u32;
    let opts = video_options(&fmt, (p.width, p.height, fps), encoders().await?)?;
    let s = |v: &str| v.to_owned();
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-n", "-f", "rawvideo"]
        .map(String::from)
        .into();
    let pix = if opaque { "rgb24" } else { "rgba" };
    a.extend([
        s("-pix_fmt"),
        s(pix),
        s("-s"),
        format!("{}x{}", p.width, p.height),
    ]);
    a.extend([s("-framerate"), rate_of(p), s("-i"), s("-")]);
    a.extend(LOCAL_ONLY.map(s));
    a.extend([
        s("-i"),
        input.to_string_lossy().into_owned(),
        s("-map"),
        s("0:v"),
    ]);
    match opts.audio_codec.filter(|_| p.has_audio) {
        Some(codec) => a.extend([s("-map"), s("1:a:0"), s("-c:a"), s(codec), s("-shortest")]),
        None => a.push(s("-an")),
    }
    a.extend(opts.args);
    if fmt == ExportFormat::Webm {
        // The speed the proxies use: libvpx's default took 43 s for 10 s of
        // 1080p on its own, 14 s like this, at about the same size (I8).
        a.extend(["-deadline", "good", "-cpu-used", "4"].map(String::from));
    }
    a.push(out.to_string_lossy().into_owned());
    Ok(a)
}

/// The clip's clean plate: nine frames across it, the per-pixel median of
/// them (`tmedian`), as RGB. On a locked-off shot that is the background.
pub(crate) async fn clean_plate(input: &Path, p: &ProbeReport) -> Result<Vec<u8>, MediaError> {
    let rate = 9.0 / p.duration_s().max(0.1);
    // tmedian emits only frames with a full window: the one frame is all nine.
    let vf = format!("fps={rate:.6},tmedian=radius=4");
    let mut cmd = tokio::process::Command::new(ffmpeg()?);
    cmd.args(["-v", "error"])
        .args(LOCAL_ONLY)
        .arg("-i")
        .arg(input);
    cmd.args([
        "-vf",
        &vf,
        "-frames:v",
        "1",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-",
    ])
    .kill_on_drop(true);
    crate::infra::process::prepare(&mut cmd);
    let out = cmd.output().await?;
    let want = (p.width * p.height * 3) as usize;
    if !out.status.success() || out.stdout.len() != want {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(MediaError::Ffmpeg(format!(
            "no clean plate: {}",
            why.trim()
        )));
    }
    Ok(out.stdout)
}

#[cfg(test)]
#[path = "tests/matte_run.rs"]
mod tests;
