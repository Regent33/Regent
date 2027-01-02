//! A motion's poster, with its timeline checked on the way. One walk forward
//! through a few moments (`domain::timeline`), each taken small, so it stays
//! cheap at 4K; the full-size poster when the walk passes it; then one seek
//! back to the start. Up to the poster, everything fails as the poster always
//! did. After it, the checks are best effort under a time limit: they only
//! ever add warnings, never fail the write. The stills are kept as one picture.

use super::click_check::poster_clicked;
use super::contact_sheet::contact_sheet;
use super::export_pages as pages;
use super::session::PageSession;
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use crate::domain::phone::{self, Words};
use crate::domain::timeline::{
    POSTER, blank_warning, one_shot_warning, sample_ms, still_from, still_warning,
};
use std::path::Path;
use std::time::{Duration, Instant};

const TEXT_JS: &str = include_str!("../infra/text.js");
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

#[derive(Default)]
pub(super) struct Checked {
    pub png: Vec<u8>,
    /// A motion's sampled moments as one JPEG (`contact_sheet`).
    pub stills: Option<Vec<u8>>,
    pub blocked: Vec<String>,
    /// What is wrong in the pictures: an empty frame, words a phone covers.
    pub looks: Vec<String>,
    /// Where the page does not follow its timeline, for the model to fix.
    pub warnings: Vec<String>,
}

/// What the walk has seen so far. It outlives the time limit, so a slow
/// machine still shows the moments it got to.
#[derive(Default)]
struct Seen {
    stills: Vec<Vec<u8>>,
    /// The text on a vertical film, moment by moment.
    words: Vec<(f64, Vec<Words>)>,
}

impl Seen {
    async fn look(
        &mut self,
        on: &PageSession,
        comp: &Composition,
        ms: f64,
    ) -> Result<(), MediaError> {
        on.seek(ms).await?;
        self.stills.push(on.capture_small(SMALL).await?);
        if phone::is_vertical(comp.width, comp.height) {
            let words = on.eval(TEXT_JS).await.unwrap_or_default();
            let words = serde_json::from_value(words).unwrap_or_default();
            self.words.push((ms, words));
        }
        Ok(())
    }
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
            ..Checked::default()
        });
    };
    let started = Instant::now();
    let session = PageSession::open(dir, comp).await?;
    let times = sample_ms(duration_s);
    let mut seen = Seen::default();
    for &ms in &times[..=POSTER] {
        seen.look(&session, comp, ms).await?;
    }
    pages::check(&session)?;
    let png = session.capture_png().await?;
    let limit = started.elapsed().max(LIMIT_FLOOR);
    let warnings =
        tokio::time::timeout(limit, checks(&session, comp, &times, &mut seen, duration_s))
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or_default();
    let blank: Vec<f64> = (times.iter().zip(&seen.stills))
        .filter(|(_, still)| one_colour(still))
        .map(|(ms, _)| *ms)
        .collect();
    let mut looks: Vec<String> = blank_warning(&blank).into_iter().collect();
    looks.extend(phone::faults(&seen.words, comp.width, comp.height));
    Ok(Checked {
        png,
        stills: contact_sheet(&seen.stills, &times),
        blocked: session.blocked(),
        looks,
        warnings,
    })
}

/// The rest of the walk, then the two checks.
async fn checks(
    session: &PageSession,
    comp: &Composition,
    times: &[f64],
    seen: &mut Seen,
    duration_s: f64,
) -> Result<Vec<String>, MediaError> {
    for &ms in &times[POSTER + 1..] {
        seen.look(session, comp, ms).await?;
    }
    let frames = &seen.stills;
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

/// Nothing to see: every pixel has the colour of the first.
fn one_colour(still: &[u8]) -> bool {
    image::load_from_memory(still).is_ok_and(|still| {
        let still = still.to_rgba8();
        let first = still.get_pixel(0, 0).0;
        let same =
            |p: &image::Rgba<u8>| (p.0.iter().zip(first)).all(|(x, y)| x.abs_diff(y) <= TOLERANCE);
        still.pixels().all(same)
    })
}

#[cfg(test)]
#[path = "tests/phone_check.rs"]
mod phone_tests;
#[cfg(test)]
#[path = "tests/timeline_check.rs"]
mod tests;
