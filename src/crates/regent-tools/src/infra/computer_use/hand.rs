//! Regent's own cursor. The App draws it over the screen, flying to where an
//! action happens, so the user sees what Regent does without their own mouse
//! moving. One posted message an action, to a hidden window of the App's
//! (`hand.rs` there reads it); with no App there is nothing to show and
//! nothing to wait for.

use super::contract::{Action, Button};
use super::manner::{PointerSpeed, pointer_speed};
use crate::domain::strokes::pixel;
use std::time::Duration;

/// How long the cursor flies, and a click waits for it, so that things happen
/// under it (`FLIGHTS` in the App's hand.rs).
fn flight(speed: PointerSpeed) -> Duration {
    Duration::from_millis(match speed {
        PointerSpeed::Normal => 180,
        PointerSpeed::Slow => 600,
        PointerSpeed::Fast => 90,
    })
}

/// What the App is told: which act, where (none for the keyboard), and a drag's
/// end or a scroll's direction.
type Act = (u32, Option<(i32, i32)>, (i32, i32));

/// The numbers are shared with the App's `hand.rs`, where 8 only points.
fn act(action: &Action, middle: (i32, i32)) -> Option<Act> {
    Some(match action {
        Action::Click { x, y, kind } => {
            // The App knows these four: the others look like a click.
            let act = match (kind.times, kind.button) {
                (0, _) => 8,
                (_, Button::Right) => 3,
                (1, _) => 1,
                _ => 2,
            };
            (act, Some((*x, *y)), (0, 0))
        }
        Action::Scroll {
            at,
            across,
            notches,
        } => {
            // Down and right are positive on a screen; a wheel's up is.
            let way = if *across {
                (notches.signum(), 0)
            } else {
                (0, -notches.signum())
            };
            (4, Some(at.unwrap_or(middle)), way)
        }
        Action::Drag { from, to, .. } => (5, Some(*from), *to),
        Action::Trace { lines, .. } => {
            let first = lines.first()?.first()?;
            (5, Some(pixel(*first)), pixel(*lines.last()?.last()?))
        }
        Action::Type { .. } => (6, None, (0, 0)),
        Action::Key { .. } => (7, None, (0, 0)),
        _ => return None,
    })
}

/// Whether `action` happens at a place the user should see Regent reach
/// first. The keyboard has none, and a plain scroll moves the whole window.
fn waits(action: &Action) -> bool {
    !matches!(
        action,
        Action::Key { .. } | Action::Type { .. } | Action::Scroll { at: None, .. }
    )
}

/// Show `action` with Regent's cursor. How long to wait for it to get there:
/// none when it has no place of its own, or no App shows it.
pub(super) fn show(action: &Action, middle: (i32, i32)) -> Duration {
    let speed = pointer_speed();
    match act(action, middle) {
        Some(act) if tell(act, speed) && waits(action) => flight(speed),
        _ => Duration::ZERO,
    }
}

/// Fly there and stay a moment, doing nothing. Whether an App shows it.
pub(super) fn points_at(x: i32, y: i32) -> bool {
    tell((8, Some((x, y)), (0, 0)), pointer_speed())
}

/// Two screen coordinates in one message word.
#[cfg_attr(not(windows), allow(dead_code))]
fn pack((x, y): (i32, i32)) -> i64 {
    (i64::from(x) << 32) | i64::from(y as u32)
}

/// Posts to every App window that shows the cursor; whether there was one.
/// The message is the act and, in sixteens, the speed.
#[cfg(windows)]
fn tell((act, at, to): Act, speed: PointerSpeed) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (class, title) = (wide("Static"), wide("RegentHand"));
    let nowhere = (i32::MIN, i32::MIN);
    // A test must not move the cursor of an App that is really running.
    if cfg!(test) {
        return false;
    }
    let mut window = std::ptr::null_mut();
    let mut told = false;
    loop {
        // SAFETY: live, terminated names; a null result ends the loop,
        // and posting copies three integers without waiting.
        unsafe {
            window = wm::FindWindowExW(wm::HWND_MESSAGE, window, class.as_ptr(), title.as_ptr());
            if window.is_null() {
                return told;
            }
            let at = pack(at.unwrap_or(nowhere));
            let message = wm::WM_APP + 16 * speed as u32 + act;
            told |= wm::PostMessageW(window, message, at as usize, pack(to) as isize) != 0;
        }
    }
}

#[cfg(not(windows))]
fn tell(_: Act, _: PointerSpeed) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::super::ClickKind;
    use super::*;

    #[test]
    fn each_mouse_action_is_shown_where_it_happens() {
        let kind = ClickKind::RIGHT;
        let click = Action::Click { x: -5, y: 9, kind };
        assert_eq!(act(&click, (0, 0)), Some((3, Some((-5, 9)), (0, 0))));
        let scroll = |across, notches| Action::Scroll {
            at: None,
            across,
            notches,
        };
        assert_eq!(
            act(&scroll(false, -3), (7, 8)),
            Some((4, Some((7, 8)), (0, 1))),
            "down"
        );
        assert_eq!(
            act(&scroll(true, 2), (7, 8)),
            Some((4, Some((7, 8)), (1, 0))),
            "right"
        );
        let drag = Action::Drag {
            from: (1, 2),
            to: (3, 4),
            kind: ClickKind::LEFT,
        };
        assert_eq!(act(&drag, (0, 0)), Some((5, Some((1, 2)), (3, 4))));
        assert!(act(&Action::Screenshot, (0, 0)).is_none());
    }

    #[test]
    fn a_scroll_with_no_place_of_its_own_does_not_wait_for_the_cursor() {
        let scroll = |at| Action::Scroll {
            at,
            across: false,
            notches: -5,
        };
        assert!(!waits(&scroll(None)));
        assert!(waits(&scroll(Some((4, 4)))));
        let kind = ClickKind::LEFT;
        assert!(waits(&Action::Click { x: 1, y: 1, kind }));
        assert!(!waits(&Action::Key {
            combo: "f5".into(),
            hold_ms: 0
        }));
    }

    #[test]
    fn a_point_left_of_the_main_screen_survives_the_trip() {
        let word = pack((-2880, -7));
        assert_eq!(((word >> 32) as i32, word as i32), (-2880, -7));
    }
}
