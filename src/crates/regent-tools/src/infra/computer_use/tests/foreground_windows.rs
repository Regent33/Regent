//! Asked of the real desktop; nothing is clicked or moved. This program, like
//! the engine, isn't aware of display scaling: at 150% an unwrapped lookup
//! answers for another place (owner's PC, 2026-12-23: 57% of the front window).

use super::*;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

fn screen() -> (i32, i32) {
    // SAFETY: plain lookups.
    aware(|| unsafe {
        (
            wm::GetSystemMetrics(wm::SM_CXSCREEN),
            wm::GetSystemMetrics(wm::SM_CYSCREEN),
        )
    })
}

#[test]
fn a_point_is_looked_up_in_the_screens_own_pixels() {
    let (width, height) = screen();
    let wrong = |&(x, y): &(i32, i32)| window_at(x, y) != aware(|| window_at(x, y));
    let points = (1..16).flat_map(|c| (1..10).map(move |r| (width * c / 16, height * r / 10)));
    // Asked twice: a window may open or close between the two lookups.
    let missed: Vec<_> = points.filter(wrong).filter(wrong).collect();
    assert!(missed.is_empty(), "another window at {missed:?}");
}

#[test]
fn the_taskbar_can_be_clicked_though_it_is_never_in_front() {
    let class: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
    let mut r = RECT::default();
    // SAFETY: a zero-ended name and an owned out-buffer.
    let tray = aware(|| unsafe {
        let tray = wm::FindWindowW(class.as_ptr(), std::ptr::null());
        wm::GetWindowRect(tray, &mut r);
        tray as isize
    });
    let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    // No taskbar here, or something covers it: nothing to ask.
    if tray == 0 || aware(|| window_at(x, y)) != tray {
        return;
    }
    assert!(is_taskbar(tray));
    assert_ne!(holds_point(x, y), Some(false));
    assert!(!is_taskbar(0));
}
