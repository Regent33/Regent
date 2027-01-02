//! Plans one edit operation: validates its numbers and decides the filters,
//! inputs and mapping. `edit::assemble` turns the plan into a command line.

use super::composition::{MAX_AREA, MAX_LONG_SIDE, MIN_SIDE};
use super::edit::EditOp;
use super::edit_captions::captions_name;
use super::edit_cmd::Step;
use super::error::MediaError;
use super::probe::ProbeReport;
use super::{edit_graph, edit_key};

pub(super) fn invalid(m: String) -> MediaError {
    MediaError::Invalid(m)
}

pub(super) fn time(name: &str, v: f64) -> Result<f64, MediaError> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(invalid(format!(
            "{name} {v} must be a number of seconds, 0 or more"
        )))
    }
}

/// `start < end <= duration` (one frame of slack for the rounding).
pub(super) fn span(op: &str, start: f64, end: f64, p: &ProbeReport) -> Result<(), MediaError> {
    let (start, end) = (time("start", start)?, time("end", end)?);
    let dur = p.duration_s();
    if start >= end {
        return Err(invalid(format!(
            "{op}: start {start} must be before end {end}"
        )));
    }
    if end > dur + 1.0 / p.fps {
        return Err(invalid(format!(
            "{op}: end {end} is past the end of the clip ({dur:.3} s)"
        )));
    }
    Ok(())
}

fn even_size(w: u32, h: u32) -> Result<(), MediaError> {
    let ok = |v: u32| v >= MIN_SIDE && v.is_multiple_of(2);
    if !ok(w) || !ok(h) {
        return Err(invalid(format!(
            "resize {w}x{h}: both sides must be even and at least {MIN_SIDE}"
        )));
    }
    if w.max(h) > MAX_LONG_SIDE || u64::from(w) * u64::from(h) > MAX_AREA {
        return Err(invalid(format!(
            "resize {w}x{h}: limited to 3840 on a side and 3840x2160 in area"
        )));
    }
    Ok(())
}

fn atempo_chain(mut f: f64) -> Vec<String> {
    let mut v = Vec::new();
    while f < 0.5 {
        v.push("atempo=0.5".to_owned());
        f /= 0.5;
    }
    v.push(format!("atempo={f}"));
    v
}

pub(super) fn plan(op: &EditOp, p: &ProbeReport) -> Result<Step, MediaError> {
    let mut s = Step::default();
    let strs = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    match op {
        EditOp::Trim { start, end } => {
            span("trim", *start, *end, p)?;
            s.pre = strs(&["-ss", &start.to_string(), "-to", &end.to_string()]);
        }
        EditOp::Cut { start, end } => {
            span("cut", *start, *end, p)?;
            s.graph = Some(edit_graph::cut(*start, *end, p)?);
        }
        EditOp::Concat { .. } => return Err(invalid("concat must be the first operation".into())),
        EditOp::Crop {
            x,
            y,
            width,
            height,
        } => {
            if *width < 2 || *height < 2 || !width.is_multiple_of(2) || !height.is_multiple_of(2) {
                return Err(invalid(format!(
                    "crop {width}x{height}: both sides must be even and at least 2"
                )));
            }
            // Widened first: x + width can pass u32 (a panic in debug, a wrap in release).
            let past = |at: u32, len: u32, of: u32| u64::from(at) + u64::from(len) > u64::from(of);
            if past(*x, *width, p.width) || past(*y, *height, p.height) {
                return Err(invalid(format!(
                    "crop {width}x{height} at {x},{y} does not fit in {}x{}",
                    p.width, p.height
                )));
            }
            s.vf.push(format!("crop={width}:{height}:{x}:{y}"));
            s.dims = Some((*width, *height));
        }
        EditOp::Resize { width, height } => {
            even_size(*width, *height)?;
            s.vf.push(format!("scale={width}:{height}"));
            s.dims = Some((*width, *height));
        }
        EditOp::Speed { factor } => {
            if !(factor.is_finite() && (0.25..=4.0).contains(factor)) {
                return Err(invalid(format!(
                    "speed factor {factor} must be between 0.25 and 4"
                )));
            }
            s.vf.push(format!("setpts=PTS/{factor}"));
            if p.has_audio {
                s.af = atempo_chain(*factor);
            }
        }
        EditOp::Fps { fps } => {
            if !(1..=60).contains(fps) {
                return Err(invalid(format!("fps {fps} must be between 1 and 60")));
            }
            s.vf.push(format!("fps={fps}"));
            s.fps = Some(*fps);
        }
        EditOp::Overlay {
            input,
            x,
            y,
            start,
            end,
        } => {
            s.extra_inputs.push(input.clone());
            s.graph = Some(edit_graph::overlay((*x, *y), *start, *end, p)?);
        }
        EditOp::Captions { file, font_size } => {
            let mut f = format!("subtitles={}", captions_name(file)?);
            if let Some(n) = font_size {
                if !(6..=200).contains(n) {
                    return Err(invalid(format!("font_size {n} must be between 6 and 200")));
                }
                f += &format!(":force_style=FontSize={n}");
            }
            s.vf.push(f);
        }
        EditOp::AudioReplace { input } => {
            s.extra_inputs.push(input.clone());
            s.maps = strs(&["0:v", "1:a"]);
            s.pre = strs(&["-t", &format!("{:.6}", p.duration_s())]);
        }
        EditOp::AudioMix {
            input,
            volume,
            duck,
        } => {
            s.extra_inputs.push(input.clone());
            s.graph = Some(edit_graph::audio_mix(*volume, *duck, p)?);
        }
        EditOp::Mute => s.mute = true,
        EditOp::AudioFade { fade_in, fade_out } => s.af = fades(*fade_in, *fade_out, p)?,
        EditOp::ChromaKey {
            color,
            similarity,
            blend,
        } => s.vf = edit_key::chroma_key(color, *similarity, *blend)?,
        EditOp::BackgroundKey {
            threshold,
            similarity,
            blend,
        } => {
            s.vf.push(edit_key::background_key(*threshold, *similarity, *blend)?)
        }
        EditOp::Color {
            brightness,
            contrast,
            saturation,
            gamma,
        } => s.vf.push(edit_key::color(
            *brightness,
            *contrast,
            *saturation,
            *gamma,
        )?),
        EditOp::Loudnorm { target, master } => s.af = edit_key::loudnorm(*target, *master, p)?,
        // Runs frame by frame through the model (application::matte_run).
        EditOp::Matte { .. } => return Err(invalid("matte is not one ffmpeg run".into())),
        EditOp::Transcode { .. } => {}
    }
    Ok(s)
}

fn fades(
    fade_in: Option<f64>,
    fade_out: Option<f64>,
    p: &ProbeReport,
) -> Result<Vec<String>, MediaError> {
    if !p.has_audio {
        return Err(invalid("audio_fade: the input has no audio".into()));
    }
    if fade_in.is_none() && fade_out.is_none() {
        return Err(invalid("audio_fade needs fade_in, fade_out or both".into()));
    }
    let dur = p.duration_s();
    let mut v = Vec::new();
    if let Some(d) = fade_in {
        let d = time("fade_in", d)?.min(dur);
        v.push(format!("afade=t=in:st=0:d={d}"));
    }
    if let Some(d) = fade_out {
        let d = time("fade_out", d)?.min(dur);
        v.push(format!("afade=t=out:st={:.6}:d={d}", dur - d));
    }
    Ok(v)
}
