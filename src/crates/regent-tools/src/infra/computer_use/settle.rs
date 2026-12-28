//! Waits for the screen to stop changing after an action, so the next look
//! (or click) sees the app as it settled, not mid-repaint.

use crate::infra::screen::capture::Frame;
use std::future::Future;
use std::time::Duration;
use tokio::time::Instant;

/// How long the screen must hold still, the longest we wait, and how often
/// we look.
pub(super) const STILL: Duration = Duration::from_millis(300);
pub(super) const CAP: Duration = Duration::from_secs(2);
pub(super) const EVERY: Duration = Duration::from_millis(100);

/// How the wait ended.
pub(in crate::infra) struct Settled {
    pub(in crate::infra) settled: bool,
    pub(in crate::infra) waited_ms: u64,
}

/// Samples `frame` (a small greyscale picture of the window in front) every
/// `every` until `still` passes with no change, or `cap` runs out. A frame
/// error ends the wait unsettled; it never fails the action.
pub(in crate::infra) async fn settle<F, Fut>(
    mut frame: F,
    still: Duration,
    cap: Duration,
    every: Duration,
) -> Settled
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<Frame, String>>,
{
    let start = Instant::now();
    let deadline = start + cap;
    // Capture itself can stall. Include the very first frame in the budget.
    let settled = tokio::time::timeout_at(deadline, async {
        let Ok(mut last) = frame().await else {
            return false;
        };
        let mut unchanged_since = Instant::now();
        loop {
            // Do not replay missed ticks after a slow capture. A burst of
            // identical frames is no evidence of a full quiet interval.
            tokio::time::sleep(every).await;
            let Ok(now) = frame().await else {
                return false;
            };
            let sampled = Instant::now();
            if sampled >= deadline {
                return false;
            }
            if !same(&last, &now) {
                unchanged_since = sampled;
            } else if sampled.duration_since(unchanged_since) >= still {
                return true;
            }
            last = now;
        }
    })
    .await
    .unwrap_or(false);
    Settled {
        settled,
        waited_ms: start.elapsed().as_millis() as u64,
    }
}

/// A pixel moved when it changed by more than this, on the 0-255 scale.
const PIXEL_STEP: u8 = 24;
/// Frames are compared in square tiles of this many pixels a side.
const TILE: usize = 8;
/// A tile moved once this many of its pixels did; one pixel (a caret's
/// corner) is not a repaint.
const MIN_MOVED: u8 = 2;

/// Counted per tile, not averaged and not over the whole frame: a mean let a
/// spinner a few pixels wide in a large window pass as calm (9 of 20 live
/// trials read the screen before the result appeared, 2026-11-03), and a
/// frame-wide count lets two stray pixels far apart read as a repaint. Any
/// one tile with movement is a change. A different size is a change too.
pub(super) fn same(a: &Frame, b: &Frame) -> bool {
    if a.width != b.width || a.luma.len() != b.luma.len() {
        return false;
    }
    let width = a.width.max(1);
    let mut moved = vec![0u8; width.div_ceil(TILE)];
    for (y, (row_a, row_b)) in a.luma.chunks(width).zip(b.luma.chunks(width)).enumerate() {
        if y % TILE == 0 {
            moved.fill(0);
        }
        for (x, (p, q)) in row_a.iter().zip(row_b).enumerate() {
            if p.abs_diff(*q) > PIXEL_STEP {
                moved[x / TILE] += 1;
                if moved[x / TILE] >= MIN_MOVED {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
#[path = "tests/settle.rs"]
mod tests;
