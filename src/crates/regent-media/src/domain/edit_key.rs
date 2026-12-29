//! See-through pixels, colour and loudness for `edit_video`: `chroma_key` (a
//! green or blue screen, plus `despill` for the colour it leaves on edges),
//! `background_key` (a locked-off shot against its first frame), `color`
//! (the `eq` filter) and `loudnorm`. Every number is bounded here, and a
//! colour is only ever `#rrggbb`, so nothing the model writes reaches a
//! filter string unchecked.

use super::edit_plan::invalid;
use super::error::MediaError;
use super::probe::ProbeReport;

/// `value` (or `default`) when it lies in `range`, else a plain refusal.
fn bounded(
    name: &str,
    value: Option<f64>,
    default: f64,
    range: std::ops::RangeInclusive<f64>,
) -> Result<f64, MediaError> {
    let v = value.unwrap_or(default);
    if v.is_finite() && range.contains(&v) {
        return Ok(v);
    }
    Err(invalid(format!(
        "{name} {v} must be {} to {}",
        range.start(),
        range.end()
    )))
}

fn hex(color: &str) -> Result<[u8; 3], MediaError> {
    let bad = || invalid(format!("color '{color}' must be #rrggbb, like #00ff00"));
    let digits = color
        .strip_prefix('#')
        .filter(|d| d.len() == 6)
        .ok_or_else(bad)?;
    let byte =
        |i: usize| u8::from_str_radix(digits.get(i..i + 2).ok_or_else(bad)?, 16).map_err(|_| bad());
    Ok([byte(0)?, byte(2)?, byte(4)?])
}

pub(super) fn chroma_key(
    color: &str,
    similarity: Option<f64>,
    blend: Option<f64>,
) -> Result<Vec<String>, MediaError> {
    let [r, g, b] = hex(color)?;
    let s = bounded("similarity", similarity, 0.1, 0.01..=1.0)?;
    let k = bounded("blend", blend, 0.05, 0.0..=1.0)?;
    let mut vf = vec![format!(
        "chromakey=color=0x{r:02x}{g:02x}{b:02x}:similarity={s}:blend={k}"
    )];
    if g > r && g >= b {
        vf.push("despill=type=green".into());
    } else if b > r && b > g {
        vf.push("despill=type=blue".into());
    }
    Ok(vf)
}

pub(super) fn background_key(
    threshold: Option<f64>,
    similarity: Option<f64>,
    blend: Option<f64>,
) -> Result<String, MediaError> {
    let t = bounded("threshold", threshold, 0.08, 0.0..=1.0)?;
    let s = bounded("similarity", similarity, 0.1, 0.0..=1.0)?;
    let k = bounded("blend", blend, 0.0, 0.0..=1.0)?;
    Ok(format!(
        "backgroundkey=threshold={t}:similarity={s}:blend={k}"
    ))
}

pub(super) fn color(
    brightness: Option<f64>,
    contrast: Option<f64>,
    saturation: Option<f64>,
    gamma: Option<f64>,
) -> Result<String, MediaError> {
    let given = [
        ("brightness", brightness, -1.0..=1.0),
        ("contrast", contrast, 0.0..=3.0),
        ("saturation", saturation, 0.0..=3.0),
        ("gamma", gamma, 0.1..=10.0),
    ];
    let mut parts = Vec::new();
    for (name, value, range) in given {
        if let Some(v) = value {
            parts.push(format!("{name}={}", bounded(name, Some(v), 0.0, range)?));
        }
    }
    if parts.is_empty() {
        return Err(invalid(
            "color needs brightness, contrast, saturation or gamma".into(),
        ));
    }
    Ok(format!("eq={}", parts.join(":")))
}

pub(super) fn loudnorm(target: Option<f64>, p: &ProbeReport) -> Result<Vec<String>, MediaError> {
    if !p.has_audio {
        return Err(invalid("loudnorm: the input has no sound".into()));
    }
    let i = bounded("loudnorm target", target, -14.0, -30.0..=-5.0)?;
    Ok(vec![
        format!("loudnorm=I={i}:TP=-1.5:LRA=11"),
        "aresample=48000".into(),
    ])
}
