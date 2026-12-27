//! Cut-outs: the size MODNet runs at, the smoothing that keeps a matte's edges
//! from flickering between frames, and how a matte becomes an output frame.
//! Pure; `infra/matte.rs` runs the model and `application/matte_run.rs` the
//! pipes.

use super::composition::{MAX_AREA, MAX_LONG_SIDE};
use super::error::MediaError;

/// MODNet's short side; both sides are multiples of 32.
pub const SHORT_SIDE: u32 = 512;
/// The model's long side at most: a tall phone clip (19.5:9) still gets 512
/// on its short side, and an 8192x32 strip can't ask for gigabytes (critic I7).
pub const LONG_SIDE: u32 = 1152;
/// How much a new frame's matte counts against the last one's.
pub const WEIGHT: f32 = 0.6;

/// What stays opaque: the person (`subject`) or everything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Subject,
    Background,
}

impl Keep {
    pub fn parse(word: &str) -> Result<Self, MediaError> {
        match word {
            "subject" => Ok(Self::Subject),
            "background" => Ok(Self::Background),
            other => Err(MediaError::Invalid(format!(
                "matte keep '{other}' must be subject or background"
            ))),
        }
    }
}

/// The model's input size for a `w` x `h` frame: the short side 512, the long
/// side in proportion but at most [`LONG_SIDE`], both multiples of 32.
#[must_use]
pub fn model_size(w: u32, h: u32) -> (u32, u32) {
    let (short, long) = (f64::from(w.min(h).max(1)), f64::from(w.max(h).max(1)));
    let scale = (f64::from(SHORT_SIDE) / short).min(f64::from(LONG_SIDE) / long);
    let to32 =
        |v: u32| ((f64::from(v) * scale / 32.0).round() as u32).clamp(1, LONG_SIDE / 32) * 32;
    (to32(w), to32(h))
}

/// Refuses a clip bigger than a composition may be: each frame is held at
/// full size while the model runs.
pub fn check_size(w: u32, h: u32) -> Result<(), MediaError> {
    if w.max(h) <= MAX_LONG_SIDE && u64::from(w) * u64::from(h) <= MAX_AREA {
        return Ok(());
    }
    Err(MediaError::Invalid(format!(
        "the clip is {w}x{h}; matte takes at most {MAX_LONG_SIDE} on the long side (4K). \
         Scale it down first (edit_video scale)."
    )))
}

/// `alpha` (`mw` x `mh`, one byte a pixel) stretched to `w` x `h`, bilinear.
#[must_use]
pub fn upscale(alpha: &[u8], (mw, mh): (u32, u32), (w, h): (u32, u32)) -> Vec<u8> {
    // For each output column (row): the two source ones and the weight, of 256.
    let taps = |from: u32, to: u32| -> Vec<(usize, usize, u32)> {
        let last = f64::from(from - 1);
        (0..to)
            .map(|i| {
                let s =
                    ((f64::from(i) + 0.5) * f64::from(from) / f64::from(to) - 0.5).clamp(0.0, last);
                let lo = s.floor();
                let hi = (lo + 1.0).min(last);
                (lo as usize, hi as usize, ((s - lo) * 256.0).round() as u32)
            })
            .collect()
    };
    let (xs, ys, mw) = (taps(mw, w), taps(mh, h), mw as usize);
    let mut out = Vec::with_capacity(w as usize * h as usize);
    for &(y0, y1, fy) in &ys {
        let (r0, r1) = (&alpha[y0 * mw..][..mw], &alpha[y1 * mw..][..mw]);
        for &(x0, x1, fx) in &xs {
            let top = u32::from(r0[x0]) * (256 - fx) + u32::from(r0[x1]) * fx;
            let bottom = u32::from(r1[x0]) * (256 - fx) + u32::from(r1[x1]) * fx;
            out.push(((top * (256 - fy) + bottom * fy + (1 << 15)) >> 16) as u8);
        }
    }
    out
}

/// Blends this frame's matte (`cur`, 0 to 1) into the last one's, an EMA, so
/// a one-frame dropout on an edge is damped instead of flashing.
pub fn smooth(prev: Option<&[f32]>, cur: &mut [f32]) {
    let Some(prev) = prev.filter(|p| p.len() == cur.len()) else {
        return;
    };
    for (c, p) in cur.iter_mut().zip(prev) {
        *c = WEIGHT * *c + (1.0 - WEIGHT) * p;
    }
}

/// One output frame from `rgb` and the subject's `alpha` (one byte a pixel):
/// RGBA with the alpha (or, keeping the background, its inverse); with a
/// clean `plate`, opaque RGB where the subject is painted over by the plate.
#[must_use]
pub fn frame_out(rgb: &[u8], alpha: &[u8], keep: Keep, plate: Option<&[u8]>) -> Vec<u8> {
    let pixels = rgb.as_chunks::<3>().0.iter().zip(alpha);
    match plate {
        Some(plate) => pixels
            .zip(plate.as_chunks::<3>().0)
            .flat_map(|((px, &a), bg)| {
                let a = u16::from(a);
                let mix = |f: u8, b: u8| {
                    ((a * u16::from(b) + (255 - a) * u16::from(f) + 127) / 255) as u8
                };
                [mix(px[0], bg[0]), mix(px[1], bg[1]), mix(px[2], bg[2])]
            })
            .collect(),
        None => pixels
            .flat_map(|(px, &a)| {
                let a = if keep == Keep::Subject { a } else { 255 - a };
                [px[0], px[1], px[2], a]
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "tests/matte.rs"]
mod tests;
