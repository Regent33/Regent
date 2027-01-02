//! What a finished film sounds like, in numbers: its level, where it is
//! silent, and how far the nearest sound lies from each hard cut. Pure: the
//! log lines and samples come from `application::hearing`.

use super::loudness::{Level, TARGET};
use serde::Serialize;

/// Samples a second the starts of sounds are looked for in.
pub const RATE: u32 = 16_000;
/// 5 ms, the grain of every time here.
const HOP: usize = RATE as usize / 200;
/// A sound starts where the next 30 ms are this much louder than the 60 before.
const RISE: f64 = 5.0;
/// What lies this far under the loudest moment is not heard as a start.
const FLOOR: f64 = -45.0;
/// An ear and an eye still take this for the same moment, in seconds.
const TOGETHER: f64 = 0.08;
/// Further away than this a sound belongs to something else.
const ITS_OWN: f64 = 0.5;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Heard {
    pub lufs: f64,
    pub peak_db: f64,
    /// From and to, in seconds.
    pub silences: Vec<[f64; 2]>,
}

/// A hard cut, and how far the nearest sound starts from it: later is plus.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CutSound {
    pub at_s: f64,
    pub sound_off_s: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilmSound {
    /// What is wrong, the worst first; left out when nothing is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<String>,
    #[serde(flatten)]
    pub heard: Heard,
    pub cuts: Vec<CutSound>,
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Every number after `name` in `log`.
fn numbers(log: &str, name: &str) -> Vec<f64> {
    log.split(name)
        .skip(1)
        .filter_map(|rest| rest.split_whitespace().next()?.parse().ok())
        .collect()
}

/// A level, and the silences `silencedetect` wrote in `log`. One that lasts to
/// the end has no end in an older ffmpeg's log: `length_s` is it.
#[must_use]
pub fn heard(level: Level, log: &str, length_s: f64) -> Heard {
    let ends = numbers(log, "silence_end: ");
    let starts = numbers(log, "silence_start: ");
    let silences = starts.iter().enumerate().map(|(i, from)| {
        let to = ends.get(i).copied().unwrap_or(length_s);
        [round(from.max(0.0)), round(to)]
    });
    Heard {
        lufs: level.lufs,
        peak_db: level.peak_db,
        silences: silences.collect(),
    }
}

/// The hard cuts `scdet` wrote in `log`, in seconds.
#[must_use]
pub fn cuts(log: &str) -> Vec<f64> {
    numbers(log, "lavfi.scd.time: ")
}

/// Where sounds start in mono `samples` at [`RATE`], in seconds. Measured on
/// the change from sample to sample, where a hit stands out of a bed.
#[must_use]
pub fn starts(samples: &[f32]) -> Vec<f64> {
    let change: Vec<f64> = (samples.windows(2))
        .map(|w| f64::from(w[1] - w[0]).powi(2))
        .collect();
    let energy: Vec<f64> = change.chunks(HOP).map(|c| c.iter().sum()).collect();
    let floor = energy.iter().copied().fold(0.0, f64::max) * 10f64.powf(FLOOR / 10.0);
    let mean = |from: usize, to: usize| {
        let part = &energy[from.min(energy.len())..to.min(energy.len())];
        (part.iter().sum::<f64>() / part.len().max(1) as f64).max(floor)
    };
    // From nothing at all, before the first sample, to what comes.
    let rise: Vec<f64> = (0..energy.len())
        .map(|k| 10.0 * (mean(k, k + 6) / mean(k.saturating_sub(12), k)).log10())
        .collect();
    (0..rise.len())
        .filter(|&k| {
            let near = &rise[k.saturating_sub(10)..(k + 11).min(rise.len())];
            rise[k] >= RISE && near.iter().all(|r| *r <= rise[k])
        })
        .map(|k| k as f64 * HOP as f64 / f64::from(RATE))
        .collect()
}

/// The report of a film with these `cuts` and sounds starting at `starts`.
#[must_use]
pub fn film_sound(heard: Heard, cuts: &[f64], starts: &[f64]) -> FilmSound {
    let nearest = |cut: f64| {
        let off = starts.iter().map(|s| s - cut);
        off.min_by(|a, b| a.abs().total_cmp(&b.abs())).map(round)
    };
    let cuts: Vec<CutSound> = (cuts.iter())
        .map(|&at| CutSound {
            at_s: round(at),
            sound_off_s: nearest(at),
        })
        .collect();
    FilmSound {
        faults: faults(&heard, &cuts),
        heard,
        cuts,
    }
}

fn faults(heard: &Heard, cuts: &[CutSound]) -> Vec<String> {
    let mut out = Vec::new();
    if heard.peak_db > -1.0 {
        out.push(format!(
            "the peak is {} dB: over -1 it can crackle",
            heard.peak_db
        ));
    }
    let off = heard.lufs - TARGET;
    if off.abs() > 1.0 {
        let how = if off < 0.0 {
            "too quiet: short sounds alone can't be louder, so put a bed under them"
        } else {
            "too loud"
        };
        out.push(format!("{} LUFS, not {TARGET}: {how}", heard.lufs));
    }
    for [from, to] in heard.silences.iter().filter(|[from, to]| to - from >= 1.0) {
        out.push(format!("no sound from {from} to {to} s"));
    }
    let mut late: Vec<(f64, f64)> = (cuts.iter())
        .filter_map(|c| Some((c.at_s, c.sound_off_s?)))
        .filter(|(_, off)| (TOGETHER..=ITS_OWN).contains(&off.abs()))
        .collect();
    late.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    for (at, off) in late {
        let side = if off > 0.0 { "after" } else { "before" };
        out.push(format!(
            "the sound for the cut at {at} s comes {:.2} s {side} it",
            off.abs()
        ));
    }
    out
}

#[cfg(test)]
#[path = "tests/hearing.rs"]
mod tests;
