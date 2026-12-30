//! One edit operation's full ffmpeg command line: the plan's filters, inputs
//! and mapping, the format's encoder options, and the output last.

use super::edit::EditOp;
use super::edit_graph::Graph;
use super::edit_plan::plan;
use super::error::MediaError;
use super::export::{ExportFormat, LOCAL_ONLY};
use super::export_video::video_options;
use super::probe::ProbeReport;
use std::collections::BTreeSet;
use std::path::Path;

/// The format of the output of one run, and the encoders that can make it.
pub struct Target<'a> {
    pub fmt: ExportFormat,
    pub encoders: &'a BTreeSet<String>,
}

/// One run's worth of choices, before they become arguments.
#[derive(Default)]
pub(super) struct Step {
    pub extra_inputs: Vec<String>,
    pub pre: Vec<String>,
    pub vf: Vec<String>,
    pub af: Vec<String>,
    pub graph: Option<Graph>,
    pub maps: Vec<String>,
    pub mute: bool,
    pub dims: Option<(u32, u32)>,
    pub fps: Option<u32>,
}

/// The ffmpeg arguments for one operation: `input` to `out`. An operation
/// that makes pixels see-through needs a format that keeps them.
pub fn edit_args(
    op: &EditOp,
    input: &Path,
    out: &Path,
    p: &ProbeReport,
    t: &Target,
) -> Result<Vec<String>, MediaError> {
    if op.makes_alpha() && !matches!(t.fmt, ExportFormat::Mov | ExportFormat::Webm) {
        return Err(MediaError::Invalid(format!(
            "{} makes see-through pixels, which this format would drop; set format to mov or webm",
            op.name()
        )));
    }
    let step = plan(op, p)?;
    assemble(&[input.to_string_lossy().into_owned()], step, out, p, t)
}

/// Turns a planned step into the full command line.
pub(super) fn assemble(
    inputs: &[String],
    step: Step,
    out: &Path,
    p: &ProbeReport,
    t: &Target,
) -> Result<Vec<String>, MediaError> {
    let (w, h) = step.dims.unwrap_or((p.width, p.height));
    let fps = step
        .fps
        .unwrap_or_else(|| p.fps.round() as u32)
        .clamp(1, 60);
    let opts = video_options(&t.fmt, (w, h, fps), t.encoders)?;
    let audio = opts.audio_codec.filter(|_| !step.mute);
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-n"]
        .map(String::from)
        .into();
    for i in inputs.iter().chain(&step.extra_inputs) {
        a.extend(LOCAL_ONLY.map(String::from));
        a.extend(["-i".to_owned(), i.clone()]);
    }
    a.extend(step.pre);
    if let Some(g) = &step.graph {
        let (mut text, mut video) = (g.text.clone(), g.video.clone());
        match (&video, opts.tail_filter) {
            (Some(v), Some(tail)) => {
                text += &format!(";[{v}]{tail}[vout]");
                video = Some("vout".into());
            }
            (None, Some(tail)) => a.extend(["-vf".to_owned(), tail.to_owned()]),
            _ => {}
        }
        a.extend(["-filter_complex".to_owned(), text, "-map".to_owned()]);
        a.push(video.map_or("0:v".into(), |v| format!("[{v}]")));
        match (&g.audio, audio) {
            (Some(l), Some(_)) => a.extend(["-map".to_owned(), format!("[{l}]")]),
            (None, Some(_)) if p.has_audio => a.extend(["-map".to_owned(), "0:a?".to_owned()]),
            _ => {}
        }
    } else {
        let mut vf = step.vf;
        vf.extend(opts.tail_filter.map(str::to_owned));
        if !vf.is_empty() {
            a.extend(["-vf".to_owned(), vf.join(",")]);
        }
        if !step.af.is_empty() && audio.is_some() {
            a.extend(["-af".to_owned(), step.af.join(",")]);
        }
        for m in step.maps {
            a.extend(["-map".to_owned(), m]);
        }
    }
    match audio {
        Some(c) => a.extend(["-c:a".to_owned(), c.to_owned()]),
        None => a.push("-an".to_owned()),
    }
    a.extend(opts.args);
    a.push(out.to_string_lossy().into_owned());
    Ok(a)
}
