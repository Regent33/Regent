//! The capture handshake against a stand-in App (its own object names, so a
//! running Regent is never touched).
use super::win;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateSemaphoreW(attrs: *const u8, initial: i32, max: i32, name: *const u16) -> isize;
    fn CreateEventW(attrs: *const u8, manual: i32, initial: i32, name: *const u16) -> isize;
    fn WaitForSingleObject(h: isize, ms: u32) -> u32;
    fn CloseHandle(h: isize) -> i32;
}

fn names() -> [String; 3] {
    let id = std::process::id();
    ["Hide", "Show", "Hidden"].map(|n| format!("Local\\RegentPopupsTest{n}{id}"))
}

/// One count taken from a semaphore, or an event that is set.
fn signalled(h: isize) -> bool {
    // SAFETY: a live handle this test made.
    unsafe { WaitForSingleObject(h, 0) == 0 }
}

#[test]
fn a_capture_asks_the_app_to_hide_and_says_when_it_is_done() {
    let [hide, show, hidden] = names();
    // SAFETY: named objects this test makes and closes.
    let (h, s, e) = unsafe {
        (
            CreateSemaphoreW(std::ptr::null(), 0, 100, win::wide(&hide).as_ptr()),
            CreateSemaphoreW(std::ptr::null(), 0, 100, win::wide(&show).as_ptr()),
            // Already set: the App has hidden them, so nothing waits.
            CreateEventW(std::ptr::null(), 1, 1, win::wide(&hidden).as_ptr()),
        )
    };
    assert!(h != 0 && s != 0 && e != 0);
    let held = win::hide(&hide, &show, &hidden);
    assert_ne!(held, 0);
    assert!(signalled(h), "the App was asked to hide them");
    assert!(!signalled(s), "not shown again while capturing");
    win::show(held);
    assert!(signalled(s), "shown again once done");
    // SAFETY: closing what this test made.
    unsafe {
        for handle in [h, s, e] {
            CloseHandle(handle);
        }
    }
}

#[test]
fn with_no_app_nothing_waits_and_nothing_is_held() {
    let [hide, show, hidden] = names().map(|n| format!("{n}Absent"));
    let started = std::time::Instant::now();
    assert_eq!(win::hide(&hide, &show, &hidden), 0);
    assert!(started.elapsed().as_millis() < 100);
    win::show(0); // a no-op
}
