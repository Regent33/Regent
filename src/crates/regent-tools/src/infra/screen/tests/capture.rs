//! Unit tests for `capture` (file-size rule; same module tree via #[path]).
use super::*;

#[test]
fn a_big_monitor_is_scaled_to_the_width_cap_keeping_its_shape() {
    assert_eq!(fit((2880, 1620), 1366), (1366, 768));
    assert_eq!(fit((3840, 2160), 1366), (1366, 768));
    assert_eq!(fit((2560, 1600), 1280), (1280, 800));
}

#[test]
fn a_monitor_already_small_enough_is_left_alone() {
    assert_eq!(fit((1280, 800), 1366), (1280, 800));
    assert_eq!(fit((0, 0), 1366), (0, 0));
}

#[test]
fn every_screen_keeps_its_own_picture_and_order() {
    let screen = |x, width, shade: u8| {
        let bounds = Rect {
            x,
            y: 0,
            width,
            height: 20,
        };
        (bounds, vec![shade; width as usize * 20 * 3])
    };
    let copies = vec![screen(-40, 40, 0), screen(0, 80, 128), screen(80, 20, 255)];
    let shots = shots(copies, 40, Some((5, 5))).unwrap();
    let seen: Vec<_> = shots
        .iter()
        .map(|s| {
            let picture = image::load_from_memory(&s.jpeg).unwrap().to_luma8();
            assert_eq!(picture.dimensions(), (s.width, s.height));
            (
                s.index,
                s.bounds.x,
                s.width,
                picture[(3, 3)].0[0],
                s.is_cursor_screen,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (1, -40, 40, 0, false),
            (2, 0, 40, 128, true),
            (3, 80, 20, 255, false)
        ]
    );
}

/// Needs an interactive desktop, which CI runners may not have. Run with
/// `cargo test -p regent-tools capture -- --ignored` on a Windows machine.
#[cfg(windows)]
#[test]
#[ignore = "needs an interactive Windows desktop"]
fn every_monitor_is_captured_and_the_cursor_one_is_marked_once() {
    let shots = capture_monitors(1366).expect("capture works on a desktop");
    assert!(!shots.is_empty());
    assert_eq!(shots.iter().filter(|s| s.is_cursor_screen).count(), 1);
    for (i, shot) in shots.iter().enumerate() {
        assert_eq!(shot.index as usize, i + 1, "1-based, in order");
        assert!(shot.jpeg.starts_with(&[0xFF, 0xD8, 0xFF]), "a JPEG");
        assert!(shot.width <= 1366 && shot.height > 0);
        let screen = f64::from(shot.bounds.width) / f64::from(shot.bounds.height);
        let image = f64::from(shot.width) / f64::from(shot.height);
        assert!(
            (screen - image).abs() < 0.01,
            "shape kept: {screen} vs {image}"
        );
    }
}

#[cfg(windows)]
#[test]
#[ignore = "needs an interactive Windows desktop"]
fn a_luma_frame_is_one_byte_per_pixel_of_the_fitted_cursor_monitor() {
    let frame = capture_luma(160).expect("capture works on a desktop");
    let rows = frame.luma.len() / frame.width.max(1);
    assert!(frame.width > 0 && frame.luma.len() == frame.width * rows);
    // Two frames of an idle screen are the same picture to a settle check.
    let again = capture_luma(160).unwrap();
    assert_eq!(frame.luma.len(), again.luma.len());
}
