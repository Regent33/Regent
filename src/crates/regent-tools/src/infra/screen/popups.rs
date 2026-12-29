//! Keeps Regent's pop-ups (the Ctrl + Alt pill, Butler's arrow) out of
//! Regent's own screenshots while leaving them in everyone else's: the App
//! hides them from capture only while a capture holds [`Hidden`] (its
//! `capture_guard`, which explains why). No App, nothing to hide: nothing
//! waits. The PowerShell screenshot does the same in its script.

/// Names shared with the App's `capture_guard` (keep in step).
pub const HIDE: &str = "Local\\RegentPopupsHide";
pub const SHOW: &str = "Local\\RegentPopupsShow";
pub const HIDDEN: &str = "Local\\RegentPopupsHidden";
/// The longest a capture waits for the App to hide them; one screen
/// composition is about 16 ms.
pub const WAIT_MS: u32 = 300;

/// Held for one capture; dropping it lets the pop-ups show again.
pub struct Hidden {
    #[cfg_attr(not(windows), allow(dead_code))]
    show: isize,
}

/// Asks the App to hide its pop-ups from capture, and waits until they are.
#[must_use]
pub fn hide() -> Hidden {
    #[cfg(windows)]
    {
        Hidden {
            show: win::hide(HIDE, SHOW, HIDDEN),
        }
    }
    #[cfg(not(windows))]
    {
        Hidden { show: 0 }
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        #[cfg(windows)]
        win::show(self.show);
    }
}

#[cfg(windows)]
pub(crate) mod win {
    use std::ptr::null_mut;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenSemaphoreW(access: u32, inherit: i32, name: *const u16) -> isize;
        fn ReleaseSemaphore(h: isize, count: i32, previous: *mut i32) -> i32;
        fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
        fn WaitForSingleObject(h: isize, ms: u32) -> u32;
        fn CloseHandle(h: isize) -> i32;
    }
    const SEMAPHORE_MODIFY_STATE: u32 = 0x0002;
    const SYNCHRONIZE: u32 = 0x0010_0000;

    pub(crate) fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    /// Releases `hide` once and waits (briefly) for `hidden`. The `show`
    /// handle to release when done, 0 when no App answers.
    pub(crate) fn hide(hide: &str, show: &str, hidden: &str) -> isize {
        // SAFETY: opening named objects (0 when absent), releasing and
        // waiting on the handles opened here, and closing all but `show`.
        unsafe {
            let h = OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, 0, wide(hide).as_ptr());
            let s = OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, 0, wide(show).as_ptr());
            let ready = OpenEventW(SYNCHRONIZE, 0, wide(hidden).as_ptr());
            let ok = h != 0 && s != 0;
            if ok {
                ReleaseSemaphore(h, 1, null_mut());
                if ready != 0 {
                    WaitForSingleObject(ready, super::WAIT_MS);
                }
            }
            for handle in [h, ready, if ok { 0 } else { s }] {
                if handle != 0 {
                    CloseHandle(handle);
                }
            }
            if ok { s } else { 0 }
        }
    }

    pub(crate) fn show(s: isize) {
        if s != 0 {
            // SAFETY: the handle `hide` returned, released once and closed.
            unsafe {
                ReleaseSemaphore(s, 1, null_mut());
                CloseHandle(s);
            }
        }
    }
}

#[cfg(all(test, windows))]
#[path = "tests/popups.rs"]
mod tests;
