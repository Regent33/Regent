//! `settle` against fake frame sources with deterministic Tokio time.
use super::*;
use crate::infra::screen::capture::to_frame;

/// An 8-wide frame of `len` pixels, every one `value`.
fn flat(value: u8, len: usize) -> Frame {
    Frame {
        width: 8,
        luma: vec![value; len],
    }
}

/// A source whose frame changes at each of `at_ms` (measured from now), then
/// holds. Each change moves every pixel by 40, far past the pixel step.
fn changes_at(at_ms: &'static [u64]) -> impl FnMut() -> std::future::Ready<Result<Frame, String>> {
    let t0 = Instant::now();
    move || {
        let seen = at_ms
            .iter()
            .filter(|&&at| t0.elapsed() >= Duration::from_millis(at))
            .count();
        std::future::ready(Ok(flat((seen * 40) as u8, 64)))
    }
}

fn near(got: u64, want: u64) -> bool {
    got.abs_diff(want) <= 100
}

#[tokio::test(start_paused = true)]
async fn waits_out_a_screen_that_keeps_repainting_then_300ms_of_calm() {
    // Gaps under 300 ms between changes: never calm until the last one.
    let src = changes_at(&[0, 150, 300, 450, 600]);
    let out = settle(src, STILL, CAP, EVERY).await;
    assert!(out.settled);
    assert!(near(out.waited_ms, 900), "waited {} ms", out.waited_ms);
}

#[tokio::test(start_paused = true)]
async fn does_not_over_wait_once_the_screen_is_calm() {
    // 450 ms of quiet after the change at 150: settled at about 500.
    let out = settle(changes_at(&[0, 150, 600]), STILL, CAP, EVERY).await;
    assert!(out.settled);
    assert!(near(out.waited_ms, 500), "waited {} ms", out.waited_ms);
}

#[tokio::test(start_paused = true)]
async fn a_screen_that_never_stops_gives_up_at_the_cap() {
    let t0 = Instant::now();
    let busy = move || {
        // A new picture every 50 ms (an animation).
        let tick = t0.elapsed().as_millis() / 50;
        std::future::ready(Ok(flat((tick * 40) as u8, 64)))
    };
    let out = settle(busy, STILL, CAP, EVERY).await;
    assert!(!out.settled);
    assert!(near(out.waited_ms, 2000), "waited {} ms", out.waited_ms);
}

#[tokio::test(start_paused = true)]
async fn a_frame_error_ends_the_wait_at_once() {
    let broken = || std::future::ready(Err::<Frame, _>("no screen".to_owned()));
    let out = settle(broken, STILL, CAP, EVERY).await;
    assert!(!out.settled);
    assert!(out.waited_ms < 100, "waited {} ms", out.waited_ms);
}

#[tokio::test(start_paused = true)]
async fn a_small_spinner_in_a_big_window_is_a_change() {
    // Live sync, 2026-11-03: a three-dot spinner a few pixels wide in a
    // 900x520 window averaged under 1.0, so 9 of 20 trials "settled" while
    // it still spun and read the screen before the result appeared.
    let mut n = 0usize;
    let spinner = move || {
        n += 1;
        let mut frame = flat(10, 16_000);
        for dot in 0..6 {
            frame.luma[8_000 + (n + dot) % 12] = 200;
        }
        std::future::ready(Ok(frame))
    };
    let out = settle(spinner, STILL, CAP, EVERY).await;
    assert!(!out.settled, "a spinning frame must never count as calm");
    assert!(near(out.waited_ms, 2000), "waited {} ms", out.waited_ms);
}

#[tokio::test(start_paused = true)]
async fn a_blinking_caret_is_not_a_change() {
    // One pixel in 16000 flipping is below the two-pixel floor.
    let mut n = 0u8;
    let caret = move || {
        n = n.wrapping_add(1);
        let mut frame = flat(10, 16_000);
        frame.luma[0] = if n.is_multiple_of(2) { 255 } else { 0 };
        std::future::ready(Ok(frame))
    };
    let out = settle(caret, STILL, CAP, EVERY).await;
    assert!(out.settled);
    assert!(near(out.waited_ms, 300), "waited {} ms", out.waited_ms);
}

/// A white window of `size` with a mid-grey ring (an arc spinner) of `diameter`
/// pixels at its middle; `phase` leaves one quarter of it out, so frames differ
/// the way a rotating spinner's do.
fn window_with_spinner(size: (u32, u32), diameter: i32, phase: u32) -> Vec<u8> {
    let (w, h) = (size.0 as i32, size.1 as i32);
    let (cx, cy, r) = (w / 2, h / 2, diameter / 2);
    let mut rgb = vec![255u8; (w * h * 3) as usize];
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let (dx, dy) = (x - cx, y - cy);
            let d2 = dx * dx + dy * dy;
            let ring = d2 <= r * r && d2 >= (r - 2) * (r - 2);
            // Which quarter of the circle this pixel is in, 0..4.
            let quarter = u32::from(dx >= 0) + 2 * u32::from(dy >= 0);
            if ring && quarter != phase % 4 {
                let at = ((y * w + x) * 3) as usize;
                rgb[at..at + 3].fill(150);
            }
        }
    }
    rgb
}

#[test]
fn a_20px_spinner_in_a_2560px_window_is_a_change() {
    // The 900 px live-test window hid this: at 160 px wide a 16x16 block of a
    // 2560 px window averaged the spinner away (final review, 2026-11-04).
    use crate::infra::screen::desktop_eyes::FRAME_WIDTH;
    let size = (2560, 1400);
    let frames: Vec<Frame> = (0..4)
        .map(|phase| to_frame(window_with_spinner(size, 20, phase), size, FRAME_WIDTH).unwrap())
        .collect();
    for pair in frames.windows(2) {
        assert!(!same(&pair[0], &pair[1]), "a rotating spinner is movement");
    }
    let again = to_frame(window_with_spinner(size, 20, 0), size, FRAME_WIDTH).unwrap();
    assert!(same(&frames[0], &again), "the same picture twice is calm");
}

#[test]
fn stray_pixels_in_different_tiles_are_not_a_repaint() {
    // Two single pixels a tile apart (a caret and a clock tick) stay calm;
    // two in the same tile are movement.
    let wide = |value| Frame {
        width: 64,
        luma: vec![value; 64 * 8],
    };
    let mut moved = wide(10);
    moved.luma[0] = 255;
    moved.luma[40] = 255;
    assert!(same(&wide(10), &moved));
    moved.luma[1] = 255;
    assert!(!same(&wide(10), &moved));
}

#[tokio::test(start_paused = true)]
async fn the_deadline_includes_slow_frame_capture() {
    let capture = || async {
        tokio::time::sleep(CAP * 2).await;
        Ok(flat(10, 64))
    };
    let out = settle(capture, STILL, CAP, EVERY).await;
    assert!(!out.settled);
    assert_eq!(out.waited_ms, CAP.as_millis() as u64);
}

#[tokio::test(start_paused = true)]
async fn a_delayed_change_still_needs_a_full_quiet_interval() {
    let mut n = 0;
    let capture = move || {
        n += 1;
        let count = n;
        async move {
            if count == 2 {
                tokio::time::sleep(Duration::from_millis(600)).await;
            }
            Ok(flat(if count == 1 { 0 } else { 80 }, 64))
        }
    };
    let out = settle(capture, STILL, CAP, EVERY).await;
    assert!(out.settled);
    assert!(out.waited_ms >= 1000, "waited {} ms", out.waited_ms);
}
