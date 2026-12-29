//! Regent's pop-ups (the Ctrl + Alt pill, Butler's arrow) in a screen
//! recording, but not in Regent's own screenshots. The pill opens right by
//! the pointer, where a screen read looks first; seen, it would be described
//! as the thing being asked about. So the overlay was kept out of every
//! capture, and no one could record it (owner, 2026-10-20). Now it is hidden
//! from capture only while Regent captures: the deacon (or its PowerShell)
//! releases `HIDE` before a capture and `SHOW` after, and this thread keeps
//! count, hides on the first, waits one composition so the next frame lacks
//! it, signals `HIDDEN`, and shows it again after the last (or after
//! `STUCK_MS`, if a capture never says it's done). Names shared with
//! regent-tools' `screen::popups`.

pub const HIDE: &str = "Local\\RegentPopupsHide";
pub const SHOW: &str = "Local\\RegentPopupsShow";
pub const HIDDEN: &str = "Local\\RegentPopupsHidden";
/// A capture that never said it was done: show the overlay again anyway.
const STUCK_MS: u32 = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signal {
    Hide,
    Show,
    Stuck,
}

/// One signal applied to the captures under way: the new count, and whether
/// the overlay now hides (`Some(true)`) or shows again (`Some(false)`).
fn step(pending: u32, signal: Signal) -> (u32, Option<bool>) {
    match signal {
        Signal::Hide => (pending + 1, (pending == 0).then_some(true)),
        Signal::Show if pending > 1 => (pending - 1, None),
        Signal::Show | Signal::Stuck => (0, (pending > 0).then_some(false)),
    }
}

/// Starts the guard for the App's life; a second App (one owns these names)
/// makes no thread.
#[cfg(windows)]
pub fn start() {
    use std::ptr::null;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateSemaphoreW(attrs: *const u8, initial: i32, max: i32, name: *const u16) -> isize;
        fn CreateEventW(attrs: *const u8, manual: i32, initial: i32, name: *const u16) -> isize;
        fn SetEvent(h: isize) -> i32;
        fn ResetEvent(h: isize) -> i32;
        fn WaitForMultipleObjects(n: u32, handles: *const isize, all: i32, ms: u32) -> u32;
        fn GetLastError() -> u32;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmFlush() -> i32;
    }
    const ALREADY_EXISTS: u32 = 183;
    const INFINITE: u32 = u32::MAX;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: named kernel objects this process creates and keeps for life.
    let (hide, show, hidden) = unsafe {
        let hide = CreateSemaphoreW(null(), 0, i32::MAX, wide(HIDE).as_ptr());
        if hide == 0 || GetLastError() == ALREADY_EXISTS {
            return; // another Regent's guard already answers
        }
        let show = CreateSemaphoreW(null(), 0, i32::MAX, wide(SHOW).as_ptr());
        let hidden = CreateEventW(null(), 1, 0, wide(HIDDEN).as_ptr());
        (hide, show, hidden)
    };
    if show == 0 || hidden == 0 {
        return;
    }
    std::thread::spawn(move || {
        let handles = [hide, show];
        let mut pending = 0;
        loop {
            let wait = if pending > 0 { STUCK_MS } else { INFINITE };
            // SAFETY: two live handles this thread owns.
            let signal = match unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, wait) } {
                0 => Signal::Hide,
                1 => Signal::Show,
                0x102 => Signal::Stuck, // WAIT_TIMEOUT
                _ => return,
            };
            let (next, change) = step(pending, signal);
            pending = next;
            match change {
                Some(true) => {
                    crate::overlay::win::hide_from_capture(true);
                    // SAFETY: waits for the next composition: from then on, a
                    // capture no longer has the overlay in it.
                    unsafe {
                        DwmFlush();
                        SetEvent(hidden);
                    }
                }
                Some(false) => {
                    // SAFETY: a live event handle.
                    unsafe { ResetEvent(hidden) };
                    crate::overlay::win::hide_from_capture(false);
                }
                None => {}
            }
        }
    });
}

#[cfg(not(windows))]
pub fn start() {}

#[cfg(test)]
#[path = "tests/capture_guard.rs"]
mod tests;
