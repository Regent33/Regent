use super::*;

fn window(id: isize, program: &str, about: &str, title: &str) -> Window {
    Window {
        id,
        owner: id,
        program: program.into(),
        about: about.into(),
        title: title.into(),
        rect: Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        },
        solid: true,
    }
}

#[test]
fn the_apps_offered_are_the_ones_a_person_would_name() {
    let mut dialog = window(9, "chrome", "Google Chrome", "Open");
    dialog.owner = 1;
    let mut elsewhere = window(10, "ApplicationFrameHost", "", "Settings");
    elsewhere.rect.width = 0;
    let windows = [
        window(1, "chrome", "Google Chrome", "News"),
        window(2, "chrome", "Google Chrome", "WhatsApp"),
        window(3, "notepad", "", "Untitled"),
        window(
            4,
            "ApplicationFrameHost",
            "Application Frame Host",
            "Calculator",
        ),
        window(5, "explorer", "Windows Explorer", "Program Manager"),
        window(6, "explorer", "Windows Explorer", ""),
        window(7, "Regent", "Regent", "Regent"),
        window(8, "Signal", "Signal", "Signal"),
        dialog,
        elsewhere,
    ];
    let apps = apps_in(&windows, &[2, 8]);
    let expected = [
        ("Calculator", false),
        // One of its two windows is hidden, not the app.
        ("Google Chrome", false),
        ("notepad", false),
        ("Signal", true),
    ];
    assert_eq!(apps, expected.map(|(name, on)| (name.to_owned(), on)));
}

/// The real thing, on a small white window of the test's own: hiding it turns
/// its pixels black in the copy every picture is made from. Only that window's
/// place on the screen is looked at.
///   cargo test -p regent-tools --lib hidden_on -- --ignored --nocapture
#[cfg(windows)]
#[test]
#[ignore = "needs an interactive Windows desktop; shows a window for a second"]
fn an_app_hidden_on_the_real_screen_is_black_in_the_picture() {
    use crate::infra::screen::capture::{aware, grab};
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;

    const TITLE: &str = "Hidden app check";
    const WHITE_RECT: u32 = 6;
    let at = Rect {
        x: 120,
        y: 120,
        width: 300,
        height: 200,
    };
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (class, title) = (wide("STATIC"), wide(TITLE));
    aware(|| {
        // SAFETY: live, terminated names and a built-in class; the window
        // belongs to this thread, which pumps its messages and closes it.
        let window = unsafe {
            wm::CreateWindowExW(
                wm::WS_EX_TOPMOST | wm::WS_EX_TOOLWINDOW | wm::WS_EX_NOACTIVATE,
                class.as_ptr(),
                title.as_ptr(),
                wm::WS_POPUP | wm::WS_VISIBLE | WHITE_RECT,
                at.x,
                at.y,
                at.width,
                at.height,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        assert!(!window.is_null());
        let until = Instant::now() + Duration::from_millis(400);
        while Instant::now() < until {
            // SAFETY: plain integers, filled in by PeekMessageW.
            unsafe {
                let mut msg = std::mem::zeroed();
                while wm::PeekMessageW(&raw mut msg, null_mut(), 0, 0, wm::PM_REMOVE) != 0 {
                    wm::DispatchMessageW(&raw const msg);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let shades = || {
            let rgb = grab(at, false).unwrap();
            let bright = rgb.iter().filter(|c| **c > 200).count();
            let black = rgb.iter().filter(|c| **c == 0).count();
            (bright * 100 / rgb.len(), black * 100 / rgb.len())
        };
        let shown = shades();
        hide_apps(&[TITLE.to_owned()]);
        let start = Instant::now();
        for _ in 0..20 {
            parts().unwrap();
        }
        let each = start.elapsed() / 20;
        let hidden = shades();
        let listed = windows().unwrap().contains(&(window as isize));
        hide_apps(&[]);
        // SAFETY: the window made above, on its own thread.
        unsafe { wm::DestroyWindow(window) };
        println!("shown {shown:?}, hidden {hidden:?} (% bright, % black); a look for it: {each:?}");
        assert_eq!(shown, (100, 0), "it was not on the screen as expected");
        assert_eq!(hidden, (0, 100), "a hidden app showed");
        assert!(listed);
    });
}
