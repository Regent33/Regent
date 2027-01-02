//! How loud a soundtrack is, and how it is mastered: one gain from start to
//! end, so nothing pumps, and a limiter that holds only the peaks that would
//! pass its ceiling, for the moment they last.

use super::edit_plan::invalid;
use super::error::MediaError;

/// What YouTube, Spotify, TikTok and Instagram play at.
pub const TARGET: f64 = -14.0;
/// A finished file's peak stays under -1; this is where it counts as safe.
const PEAK: f64 = -1.3;
/// Where the limiter holds a peak at first: AAC and Opus add to it.
const CEILING: f64 = -2.0;
/// The most the limiter may take from a peak. More crushes a lone click or a
/// drum into a thud; such a film stays quieter, and its numbers say so.
const HELD: f64 = 10.0;
/// Under this there is nothing to hear, and no gain that would change it.
const SILENT: f64 = -69.0;
/// Closer to the target than this is there.
const CLOSE: f64 = 0.5;
/// `framelog=verbose` keeps the line per 100 ms out of the log.
pub const METER: &str = "ebur128=peak=true:framelog=verbose";

/// Integrated loudness (LUFS) and true peak (dB).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    pub lufs: f64,
    pub peak_db: f64,
}

/// The [`METER`]'s summary, at the end of ffmpeg's log.
#[must_use]
pub fn level(log: &str) -> Option<Level> {
    let summary = &log[log.rfind("Summary:")?..];
    let number = |name: &str, unit: &str| -> Option<f64> {
        let line = summary.lines().find_map(|l| l.trim().strip_prefix(name))?;
        line.trim().strip_suffix(unit)?.trim().parse().ok()
    };
    Some(Level {
        lufs: number("I:", "LUFS")?,
        peak_db: number("Peak:", "dBFS")?,
    })
}

/// How a mix is mastered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Master {
    pub gain_db: f64,
    pub ceiling_db: f64,
}

impl Default for Master {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            ceiling_db: CEILING,
        }
    }
}

impl Master {
    /// The first guess for a mix at level `mix`; `None` for silence.
    #[must_use]
    pub fn first(mix: Level, target: f64) -> Option<Self> {
        let heard = mix.lufs > SILENT && mix.peak_db.is_finite();
        heard.then(|| Self::default().louder(target - mix.lufs, mix))
    }

    fn louder(self, by: f64, mix: Level) -> Self {
        let most = CEILING - mix.peak_db + HELD;
        Self {
            gain_db: (self.gain_db + by).min(most),
            ..self
        }
    }

    /// A better guess, now that the encoded sound is known to be at `after`:
    /// the limiter takes loudness away and the encoder moves the peaks.
    /// `None` when it is as good as it gets.
    #[must_use]
    pub fn corrected(self, mix: Level, after: Level, target: f64) -> Option<Self> {
        let mut next = self;
        if (target - after.lufs).abs() > CLOSE {
            next = next.louder(target - after.lufs, mix);
        }
        if after.peak_db > PEAK {
            next.ceiling_db -= after.peak_db - PEAK;
        }
        (next != self).then_some(next)
    }

    /// The limiter works at 192 kHz: that is where it sees the peaks between
    /// two samples.
    #[must_use]
    pub fn filters(self) -> String {
        let limit = 10f64.powf(self.ceiling_db / 20.0);
        format!(
            "volume={:.2}dB,aresample=192000,alimiter=limit={limit:.4}:attack=5:release=50:\
             level=disabled:latency=1,aresample=48000",
            self.gain_db
        )
    }
}

/// `target` for `loudnorm`, or [`TARGET`]; refused when out of reach.
pub fn target(asked: Option<f64>) -> Result<f64, MediaError> {
    let lufs = asked.unwrap_or(TARGET);
    if (-30.0..=-5.0).contains(&lufs) {
        return Ok(lufs);
    }
    Err(invalid(format!("loudnorm target {lufs} must be -30 to -5")))
}

#[cfg(test)]
#[path = "tests/loudness.rs"]
mod tests;
