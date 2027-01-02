//! Runs a chain of edit operations: one ffmpeg run per operation, each fed the
//! previous run's file, all in a throwaway folder. Only the last run writes the
//! real output.
//!
//! ponytail: one run per op re-encodes at every step (crf 18). Fuse into one
//! filter graph if quality or time ever matters.

use super::hearing::{hear, mastered};
use super::matte_run::{MatteJob, check as matte_check, run_matte};
use super::output::{Partial, slot, step_limit};
use super::picture_film;
use crate::domain::edit::{
    EditOp, Target, captions_text, concat_args, default_format, edit_args, staged_captions_name,
};
use crate::domain::error::MediaError;
use crate::domain::export::{ExportFormat, VideoCodec};
use crate::domain::hearing::Heard;
use crate::domain::loudness::TARGET;
use crate::domain::matte::Keep;
use crate::domain::probe::ProbeReport;
use crate::infra::encoder::encoders;
use crate::infra::ffmpeg_run::ffmpeg_run;
use crate::infra::probe_run::probe;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct EditReport {
    pub path: PathBuf,
    pub steps: usize,
    pub elapsed_ms: u64,
    /// What the new sound measures; only when an operation changed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Heard>,
    /// What ffprobe read back from the finished file.
    pub probe: ProbeReport,
}

fn invalid(m: String) -> MediaError {
    MediaError::Invalid(m)
}

fn check_request(inputs: &[PathBuf], ops: &[EditOp], out: &Path) -> Result<(), MediaError> {
    if ops.is_empty() {
        return Err(invalid("edit_video needs at least one operation".into()));
    }
    if ops
        .iter()
        .skip(1)
        .any(|o| matches!(o, EditOp::Concat { .. }))
    {
        return Err(invalid("concat must be the first operation".into()));
    }
    let joins = matches!(ops[0], EditOp::Concat { .. });
    match (joins, inputs.len()) {
        (true, n) if n < 2 => return Err(invalid("concat needs two or more inputs".into())),
        (false, n) if n != 1 => {
            return Err(invalid(format!(
                "{n} inputs given; only a concat takes more than one"
            )));
        }
        _ => {}
    }
    for i in inputs {
        if i.is_dir() {
            if matches!(ops[0], EditOp::Fps { .. }) {
                continue;
            }
            return Err(invalid(format!(
                "{} is a folder: for a film of its numbered PNGs put {{\"op\":\"fps\",\"fps\":24}} \
                 first, how many of them make a second",
                i.display()
            )));
        }
        if !i.is_file() {
            return Err(invalid(format!("input {} was not found", i.display())));
        }
        if i.canonicalize().ok() == out.canonicalize().ok() && out.exists() {
            return Err(invalid("the output would overwrite an input".into()));
        }
    }
    if out.exists() {
        return Err(invalid(format!(
            "{} already exists; choose another output name",
            out.display()
        )));
    }
    Ok(())
}

/// A `matte` op as a job, or `None` for any other op.
fn matte_job(op: &EditOp) -> Result<Option<MatteJob>, MediaError> {
    let EditOp::Matte {
        keep,
        clean_plate,
        model,
    } = op
    else {
        return Ok(None);
    };
    Ok(Some(MatteJob {
        keep: Keep::parse(keep)?,
        clean_plate: clean_plate.unwrap_or(false),
        model: model.clone(),
    }))
}

/// The format to write when the caller names none: `input`'s own when it has
/// alpha, else mp4 (see [`default_format`]). Pictures become an mp4 too.
///
/// ponytail: `run_edit` probes this input again; pass the report through if
/// counting a long input's frames twice ever matters.
pub async fn default_format_of(input: &Path) -> Result<ExportFormat, MediaError> {
    if input.is_dir() {
        return Ok(ExportFormat::Mp4(VideoCodec::H264));
    }
    Ok(default_format(input, &probe(input).await?))
}

/// Applies `ops` to `inputs` (all absolute, already through the jail), writing `out`.
/// `start` is the format until a `transcode` changes it. `untrusted` (a
/// chat-platform session) runs in the one slot such sessions share.
pub async fn run_edit(
    inputs: &[PathBuf],
    ops: &[EditOp],
    start: ExportFormat,
    out: &Path,
    untrusted: bool,
) -> Result<EditReport, MediaError> {
    check_request(inputs, ops, out)?;
    // A cut-out that can't work is refused before any step runs.
    let mut at = start;
    for op in ops {
        at = op.format_after(at)?;
        if let Some(job) = matte_job(op)? {
            matte_check(&job, at)?;
        }
    }
    let enc = encoders().await?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _slot = slot(untrusted).await?;
    let began = Instant::now();
    let tmp = tempfile::Builder::new().prefix("regent-edit-").tempdir()?;
    // The last step writes to a name of its own; `out` is taken only at the end.
    let partial = Partial::beside(out);
    let (mut fmt, mut current) = (start, inputs.to_vec());
    for (i, op) in ops.iter().enumerate() {
        fmt = op.format_after(fmt)?;
        let ext = fmt.extension();
        if ext.is_empty() {
            return Err(invalid(
                "png frames are not an edit format; use render_video".into(),
            ));
        }
        let last = i + 1 == ops.len();
        let target = if last {
            partial.path().to_path_buf()
        } else {
            tmp.path().join(format!("step_{i}.{ext}"))
        };
        if let Some(job) = matte_job(op)? {
            run_matte(&current[0], &target, &job, fmt)
                .await
                .map_err(|e| MediaError::Ffmpeg(format!("step {} (matte): {e}", i + 1)))?;
            current = vec![target];
            continue;
        }
        if let (EditOp::Fps { fps }, true) = (op, current[0].is_dir()) {
            picture_film::film(&current[0], *fps, &target, &Target { fmt, encoders: enc }).await?;
            current = vec![target];
            continue;
        }
        let mut probes = Vec::new();
        for f in &current {
            probes.push(probe(f).await?);
        }
        let t = Target { fmt, encoders: enc };
        let mut args = match op {
            EditOp::Concat { .. } => concat_args(&current, &probes, op, &target, &t)?,
            _ => edit_args(op, &current[0], &target, &probes[0], &t)?,
        };
        if let EditOp::Loudnorm { target: lufs, .. } = *op {
            // Checked above; now as this very sound needs it.
            let (goal, secs) = (lufs.unwrap_or(TARGET), probes[0].duration_s());
            let codec = fmt.audio_codec().unwrap_or("pcm_s16le");
            let master = Some(mastered(&current[0], goal, secs, codec).await?);
            let op = EditOp::Loudnorm {
                target: lufs,
                master,
            };
            args = edit_args(&op, &current[0], &target, &probes[0], &t)?;
        }
        if let (Some(name), EditOp::Captions { file, .. }) = (staged_captions_name(op), op) {
            // Read once, checked, then written: what ffmpeg opens is what was checked.
            let bytes = std::fs::read(file)
                .map_err(|e| invalid(format!("captions file {file} cannot be read: {e}")))?;
            captions_text(&name, &bytes)?;
            std::fs::write(tmp.path().join(name), bytes)?;
        }
        let input_s = probes.iter().map(ProbeReport::duration_s).sum();
        if let Err(e) = ffmpeg_run(&args, tmp.path(), step_limit(input_s)).await {
            return Err(MediaError::Ffmpeg(format!(
                "step {} ({}): {e}",
                i + 1,
                op.name()
            )));
        }
        current = vec![target];
    }
    let probed = probe(partial.path()).await?;
    let sound = if probed.has_audio && ops.iter().any(EditOp::is_sound) {
        // The film is done: a measurement that fails must not cost it.
        hear(partial.path(), probed.duration_s()).await.ok()
    } else {
        None
    };
    Ok(EditReport {
        sound,
        path: partial.keep()?,
        steps: ops.len(),
        elapsed_ms: began.elapsed().as_millis() as u64,
        probe: probed,
    })
}

#[cfg(test)]
#[path = "tests/edit_run_more.rs"]
mod more_tests;
#[cfg(test)]
#[path = "tests/edit_run.rs"]
mod tests;
