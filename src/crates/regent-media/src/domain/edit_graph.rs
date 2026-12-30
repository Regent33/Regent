//! The edit operations that need a filter graph: cut, overlay and audio mix.
//! The join lives in `edit_concat`.

use super::audio_mix::DUCK;
use super::edit_plan::{invalid, time};
use super::error::MediaError;
use super::probe::ProbeReport;

/// A `-filter_complex` and the labels (no brackets) of its outputs.
/// `video: None` leaves the video stream untouched.
pub(super) struct Graph {
    pub text: String,
    pub video: Option<String>,
    pub audio: Option<String>,
}

/// Remove `start..end` and join what is left.
pub(super) fn cut(start: f64, end: f64, p: &ProbeReport) -> Result<Graph, MediaError> {
    let slack = 1.0 / p.fps;
    let mut keep: Vec<(f64, Option<f64>)> = Vec::new();
    if start > slack {
        keep.push((0.0, Some(start)));
    }
    if end < p.duration_s() - slack {
        keep.push((end, None));
    }
    if keep.is_empty() {
        return Err(invalid("cut would remove the whole clip".into()));
    }
    let range = |(a, b): &(f64, Option<f64>)| match b {
        Some(b) => format!("start={a}:end={b}"),
        None => format!("start={a}"),
    };
    let mut parts = Vec::new();
    let mut labels = String::new();
    for (i, k) in keep.iter().enumerate() {
        parts.push(format!("[0:v]trim={},setpts=PTS-STARTPTS[v{i}]", range(k)));
        labels += &format!("[v{i}]");
        if p.has_audio {
            parts.push(format!(
                "[0:a]atrim={},asetpts=PTS-STARTPTS[a{i}]",
                range(k)
            ));
            labels += &format!("[a{i}]");
        }
    }
    let a = u8::from(p.has_audio);
    let outs = if p.has_audio { "[v][a]" } else { "[v]" };
    parts.push(format!("{labels}concat=n={}:v=1:a={a}{outs}", keep.len()));
    Ok(Graph {
        text: parts.join(";"),
        video: Some("v".into()),
        audio: p.has_audio.then(|| "a".into()),
    })
}

pub(super) fn overlay(
    (x, y): (i32, i32),
    start: Option<f64>,
    end: Option<f64>,
    _p: &ProbeReport,
) -> Result<Graph, MediaError> {
    let window = match (start, end) {
        (None, None) => String::new(),
        (Some(s), None) => format!(":enable='gte(t,{})'", time("start", s)?),
        (None, Some(e)) => format!(":enable='lte(t,{})'", time("end", e)?),
        (Some(s), Some(e)) => {
            let (s, e) = (time("start", s)?, time("end", e)?);
            if s >= e {
                return Err(invalid(format!(
                    "overlay: start {s} must be before end {e}"
                )));
            }
            format!(":enable='between(t,{s},{e})'")
        }
    };
    Ok(Graph {
        text: format!("[0:v][1:v]overlay={x}:{y}{window}[v]"),
        video: Some("v".into()),
        audio: None,
    })
}

/// `input`'s sound mixed in; `duck` dips it under the clip's own sound.
pub(super) fn audio_mix(volume: f64, duck: bool, p: &ProbeReport) -> Result<Graph, MediaError> {
    if !(volume.is_finite() && (0.0..=10.0).contains(&volume)) {
        return Err(invalid(format!(
            "audio_mix volume {volume} must be 0 to 10"
        )));
    }
    let text = match (p.has_audio, duck) {
        (true, false) => {
            format!("[1:a]volume={volume}[m];[0:a][m]amix=inputs=2:normalize=0:duration=first[a]")
        }
        (true, true) => format!(
            "[0:a]asplit=2[a0][key];[1:a]volume={volume}[m];[m][key]{DUCK}[md];\
             [a0][md]amix=inputs=2:normalize=0:duration=first[a]"
        ),
        (false, _) => format!("[1:a]volume={volume}[a]"),
    };
    Ok(Graph {
        text,
        video: None,
        audio: Some("a".into()),
    })
}
