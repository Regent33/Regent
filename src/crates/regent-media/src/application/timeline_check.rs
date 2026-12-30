//! A motion's poster, with its timeline checked on the way. One walk forward
//! through a few moments (`domain::timeline`), each taken small, so it stays
//! cheap at 4K; the full-size poster when the walk passes it; then one seek
//! back to the start. Up to the poster, everything fails as the poster always
//! did. After it, the checks are best effort under a time limit: they only
//! ever add warnings, never fail the write.

use super::click_check::poster_clicked;
use super::export_pages as pages;
use super::session::PageSession;
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use crate::domain::timeline::{POSTER, one_shot_warning, sample_ms, still_from, still_warning};
use std::path::Path;
use std::time::{Duration, Instant};

/// The width the samples are taken at.
const SMALL: u32 = 320;
/// What the checks after the poster may take: as long as the poster took
/// (a busy machine slows both alike, so they still finish), and never less
/// than this. So they add about one poster's time, never more.
const LIMIT_FLOOR: Duration = Duration::from_secs(3);
/// How far one colour channel may drift and still be the same picture.
const TOLERANCE: u8 = 8;
/// One pixel in this many may differ by more: a small capture of the same
/// state is not quite stable (text edges re-raster; 33 of 57,600 pixels on
/// the 4K acceptance page), while a real change moves far more.
const NOISE: usize = 500;

pub(super) struct Checked {
    pub png: Vec<u8>,
    pub blocked: Vec<String>,
    /// Where the page does not follow its timeline, for the model to fix.
    pub warnings: Vec<String>,
}

pub(super) async fn poster_checked(dir: &Path, comp: &Composition) -> Result<Checked, MediaError> {
    if comp.kind == Kind::Prototype {
        return poster_clicked(dir, comp).await;
    }
    let Some(duration_s) = comp.duration_s.filter(|_| comp.kind == Kind::Motion) else {
        let (png, blocked) = pages::poster(dir, comp).await?;
        return Ok(Checked {
            png,
            blocked,
            warnings: Vec::new(),
        });
    };
    let started = Instant::now();
    let session = PageSession::open(dir, comp).await?;
    let times = sample_ms(duration_s);
    let mut frames = Vec::with_capacity(times.len());
    for &ms in &times[..=POSTER] {
        session.seek(ms).await?;
        frames.push(session.capture_small(SMALL).await?);
    }
    pages::check(&session)?;
    let png = session.capture_png().await?;
    let limit = started.elapsed().max(LIMIT_FLOOR);
    let warnings = tokio::time::timeout(limit, checks(&session, &times, frames, duration_s))
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    Ok(Checked {
        png,
        blocked: session.blocked(),
        warnings,
    })
}

/// The rest of the walk, then the two checks.
async fn checks(
    session: &PageSession,
    times: &[f64],
    mut frames: Vec<Vec<u8>>,
    duration_s: f64,
) -> Result<Vec<String>, MediaError> {
    for &ms in &times[POSTER + 1..] {
        session.seek(ms).await?;
        frames.push(session.capture_small(SMALL).await?);
    }
    let same: Vec<bool> = frames
        .windows(2)
        .map(|w| same_picture(&w[0], &w[1]))
        .collect();
    let mut warnings = Vec::new();
    if let Some(from) = still_from(times, &same, duration_s) {
        warnings.push(still_warning(from, duration_s));
    }
    // Seek to 0, on to the end, back to 0: a page on the clock shows its
    // first frame again. Only worth asking when something changed at all.
    if same.contains(&false) {
        // Looked at twice before saying so: a busy Mac took the picture before
        // the page had drawn it (2026-12-28).
        let mut back = false;
        for _ in 0..2 {
            session.seek(times[0]).await?;
            back = same_picture(&frames[0], &session.capture_small(SMALL).await?);
            if back {
                break;
            }
        }
        if !back {
            warnings.push(one_shot_warning(times[times.len() - 1]));
        }
    }
    Ok(warnings)
}

/// Two samples show the same picture: at most one pixel in [`NOISE`] has a
/// channel that moved by more than [`TOLERANCE`]. A sample that does not
/// decode counts as different.
fn same_picture(a: &[u8], b: &[u8]) -> bool {
    if a == b {
        return true;
    }
    let (Ok(a), Ok(b)) = (image::load_from_memory(a), image::load_from_memory(b)) else {
        return false;
    };
    let (a, b) = (a.to_rgba8(), b.to_rgba8());
    let moved = a
        .pixels()
        .zip(b.pixels())
        .filter(|(p, q)| p.0.iter().zip(q.0).any(|(x, y)| x.abs_diff(y) > TOLERANCE))
        .count();
    a.dimensions() == b.dimensions() && moved * NOISE <= a.pixels().len()
}

#[cfg(test)]
#[path = "tests/timeline_check.rs"]
mod tests;
