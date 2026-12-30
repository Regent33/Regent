//! Joining inputs: each cut to its range when one is given, normalised to
//! input 0's size, rate and pixel format, then joined end to end (`concat`)
//! or crossfaded (`xfade`, with `acrossfade` for the sound). An input with no
//! sound gets silence, and every input's sound is padded and cut to its
//! picture's length, so the sound stays in step with the picture.

use super::edit::EditOp;
use super::edit_cmd::{Step, Target, assemble};
use super::edit_graph::Graph;
use super::edit_plan::{invalid, span};
use super::error::MediaError;
use super::probe::ProbeReport;
use std::path::{Path, PathBuf};

/// The `xfade` transitions offered (each has an `acrossfade` for the sound).
pub const TRANSITIONS: [&str; 10] = [
    "fade",
    "fadeblack",
    "fadewhite",
    "dissolve",
    "wipeleft",
    "wiperight",
    "slideleft",
    "slideright",
    "circleopen",
    "circleclose",
];

/// Each input's length once cut, checked against the input itself.
fn lengths(ranges: Option<&[[f64; 2]]>, probes: &[ProbeReport]) -> Result<Vec<f64>, MediaError> {
    let Some(ranges) = ranges else {
        return Ok(probes.iter().map(ProbeReport::duration_s).collect());
    };
    if ranges.len() != probes.len() {
        return Err(invalid(format!(
            "concat ranges: one [start, end] per input ({} inputs, {} ranges)",
            probes.len(),
            ranges.len()
        )));
    }
    ranges
        .iter()
        .zip(probes)
        .map(|([s, e], p)| span("concat", *s, *e, p).map(|()| e - s))
        .collect()
}

/// The transition and its length, or `None` for a plain join.
fn crossfade<'a>(
    transition: Option<&'a str>,
    duration: Option<f64>,
    lengths: &[f64],
) -> Result<Option<(&'a str, f64)>, MediaError> {
    let Some(name) = transition else {
        return match duration {
            Some(_) => Err(invalid("concat duration needs a transition".into())),
            None => Ok(None),
        };
    };
    if !TRANSITIONS.contains(&name) {
        return Err(invalid(format!(
            "transition '{name}' must be one of {}",
            TRANSITIONS.join(", ")
        )));
    }
    let d = duration.unwrap_or(0.5);
    if !(d.is_finite() && (0.1..=2.0).contains(&d)) {
        return Err(invalid(format!(
            "transition duration {d} must be 0.1 to 2 seconds"
        )));
    }
    if let Some((i, len)) = lengths.iter().enumerate().find(|(_, len)| d >= **len) {
        return Err(invalid(format!(
            "a {d} s transition is longer than clip {} ({len:.2} s); shorten it",
            i + 1
        )));
    }
    // A middle clip fades in and out: shorter than both fades, three clips
    // would blend at once (critic M1).
    let middle = lengths
        .iter()
        .enumerate()
        .skip(1)
        .take(lengths.len().saturating_sub(2));
    if let Some((i, len)) = middle.into_iter().find(|(_, len)| 2.0 * d > **len) {
        return Err(invalid(format!(
            "clip {} ({len:.2} s) is shorter than its two {d} s transitions; shorten them",
            i + 1
        )));
    }
    Ok(Some((name, d)))
}

/// Joins `inputs` as the `concat` op `op` says.
pub fn concat_args(
    inputs: &[PathBuf],
    probes: &[ProbeReport],
    op: &EditOp,
    out: &Path,
    t: &Target,
) -> Result<Vec<String>, MediaError> {
    let EditOp::Concat {
        ranges,
        transition,
        duration,
    } = op
    else {
        return Err(invalid("concat_args joins with a concat op only".into()));
    };
    let first = probes
        .first()
        .filter(|_| inputs.len() == probes.len() && inputs.len() >= 2);
    let Some(p0) = first else {
        return Err(invalid("concat needs two or more inputs".into()));
    };
    let lens = lengths(ranges.as_deref(), probes)?;
    let fade = crossfade(transition.as_deref(), *duration, &lens)?;
    let (w, h, fps) = (p0.width, p0.height, p0.fps.round() as u32);
    let pix = if p0.pix_fmt.is_empty() {
        "yuv420p"
    } else {
        &p0.pix_fmt
    };
    let any_audio = probes.iter().any(|p| p.has_audio);
    let mut parts = Vec::new();
    for (i, p) in probes.iter().enumerate() {
        let (cut, acut) = match ranges.as_deref().map(|r| r[i]) {
            Some([s, e]) => (
                format!("trim=start={s}:end={e},setpts=PTS-STARTPTS,"),
                format!("atrim=start={s}:end={e},asetpts=PTS-STARTPTS,"),
            ),
            None => Default::default(),
        };
        parts.push(format!(
            "[{i}:v]{cut}scale={w}:{h}:force_original_aspect_ratio=decrease,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={fps},format={pix}[v{i}]"
        ));
        if any_audio {
            // acrossfade overlaps the sound's real ends, so a track shorter or
            // longer than its picture would shift every later clip (critic M1).
            parts.push(if p.has_audio {
                format!(
                    "[{i}:a]{acut}aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,\
                     apad,atrim=end={:.6}[a{i}]",
                    lens[i]
                )
            } else {
                format!("anullsrc=r=48000:cl=stereo:d={:.6}[a{i}]", lens[i])
            });
        }
    }
    let n = inputs.len();
    match fade {
        None => {
            let labels: String = (0..n)
                .map(|i| {
                    if any_audio {
                        format!("[v{i}][a{i}]")
                    } else {
                        format!("[v{i}]")
                    }
                })
                .collect();
            let outs = if any_audio { "[v][a]" } else { "[v]" };
            parts.push(format!(
                "{labels}concat=n={n}:v=1:a={}{outs}",
                u8::from(any_audio)
            ));
        }
        Some((name, d)) => {
            // Clip k comes in where the clips before it end, less the fades so far.
            let (mut v, mut a, mut at) = ("v0".to_owned(), "a0".to_owned(), 0.0);
            for k in 1..n {
                at += lens[k - 1] - d;
                let last = k + 1 == n;
                let (vo, ao) = if last {
                    ("v".into(), "a".into())
                } else {
                    (format!("x{k}"), format!("y{k}"))
                };
                parts.push(format!(
                    "[{v}][v{k}]xfade=transition={name}:duration={d}:offset={at:.6}[{vo}]"
                ));
                if any_audio {
                    parts.push(format!("[{a}][a{k}]acrossfade=d={d}[{ao}]"));
                }
                (v, a) = (vo, ao);
            }
        }
    }
    let step = Step {
        graph: Some(Graph {
            text: parts.join(";"),
            video: Some("v".into()),
            audio: any_audio.then(|| "a".into()),
        }),
        ..Step::default()
    };
    let names: Vec<String> = inputs
        .iter()
        .map(|i| i.to_string_lossy().into_owned())
        .collect();
    assemble(&names, step, out, p0, t)
}
