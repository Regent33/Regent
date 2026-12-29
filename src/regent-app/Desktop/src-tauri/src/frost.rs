//! Keeps the frosted glass behind the App. Windows draws it live only for a
//! window that has a frame and that it takes for the active one, so in full
//! screen (no frame) or with the Start menu or the Snipping Tool in front the
//! frost was gone (owner, 2026-12-26). The window keeps its sizing border in
//! full screen, where it isn't seen, and Windows is told it is still active.
//! That changes only how it is drawn: Tauri still hears of the focus as it is.

/// A window's style in full screen: the caption is off.
#[cfg_attr(not(windows), allow(dead_code))]
fn full_screen(style: u32) -> bool {
    const WS_CAPTION: u32 = 0x00C0_0000;
    style & WS_CAPTION != WS_CAPTION
}

pub fn keep(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        win::keep(hwnd.0 as isize);
    }
    #[cfg(not(windows))]
    let _ = window;
}

#[cfg(windows)]
mod win {
    use super::full_screen;

    const WM_STYLECHANGING: u32 = 0x007C;
    const WM_NCACTIVATE: u32 = 0x0086;
    const GWL_STYLE: usize = -16isize as usize;
    const WS_THICKFRAME: u32 = 0x0004_0000;
    const CORNERS: u32 = 33;
    const BORDER_COLOUR: u32 = 34;

    type SubclassProc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;

    #[repr(C)]
    struct Styles {
        _old: u32,
        new: u32,
    }

    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(hwnd: isize, f: SubclassProc, id: usize, data: usize) -> i32;
        fn DefSubclassProc(hwnd: isize, msg: u32, w: usize, l: isize) -> isize;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn DefWindowProcW(hwnd: isize, msg: u32, w: usize, l: isize) -> isize;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, name: u32, value: *const u32, size: u32) -> i32;
    }

    /// A frame comes with round corners and a line around it: none in full screen.
    fn edges(hwnd: isize, full: bool) {
        // Corners: 1 = square, 0 = as Windows likes. The line: none, or its own.
        let (corners, line) = if full {
            (1, 0xFFFF_FFFE)
        } else {
            (0, 0xFFFF_FFFF)
        };
        for (name, value) in [(CORNERS, corners), (BORDER_COLOUR, line)] {
            // SAFETY: a live window of ours, and a value that outlives the call.
            unsafe { DwmSetWindowAttribute(hwnd, name, &raw const value, 4) };
        }
    }

    /// SAFETY: called by Windows on the window's own thread. `l` points at the
    /// STYLESTRUCT of a WM_STYLECHANGING, which is there to be changed.
    unsafe extern "system" fn hear(
        hwnd: isize,
        msg: u32,
        w: usize,
        l: isize,
        _id: usize,
        _data: usize,
    ) -> isize {
        let done = unsafe { DefSubclassProc(hwnd, msg, w, l) };
        match msg {
            WM_NCACTIVATE if w == 0 => {
                unsafe { DefWindowProcW(hwnd, WM_NCACTIVATE, 1, -1) };
            }
            WM_STYLECHANGING if w == GWL_STYLE => {
                let styles = unsafe { &mut *(l as *mut Styles) };
                let full = full_screen(styles.new);
                if full {
                    styles.new |= WS_THICKFRAME;
                }
                edges(hwnd, full);
            }
            _ => {}
        }
        done
    }

    pub fn keep(hwnd: isize) {
        // SAFETY: our own window, from the thread that made it (`setup`).
        // Windows drops the hook with the window.
        unsafe { SetWindowSubclass(hwnd, hear, 0x5247, 0) };
    }
}

#[test]
fn only_a_window_without_its_caption_is_in_full_screen() {
    assert!(full_screen(0x9000_0000), "tao in full screen");
    assert!(!full_screen(0x14CF_0000), "the App's own window");
    assert!(!full_screen(0x15CF_0000), "and maximized");
}
