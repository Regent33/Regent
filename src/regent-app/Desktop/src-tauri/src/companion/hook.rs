//! Feeds [`Hold`] from a low-level keyboard hook (the technique the deacon's
//! computer-use watcher uses): real, not injected, key events from every app,
//! plus a 25 ms tick. Cues reach the App's windows as a `companion` event.
//! The hook never blocks or swallows a key: Ctrl + Alt still reaches the app
//! you are in.

use super::hold::{Cue, Hold};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tauri::AppHandle;

/// Hold to talk only listens while the chord is held; a setting turns it off.
pub static ENABLED: AtomicBool = AtomicBool::new(true);
/// This App has the keys, not another copy of Regent that is also open.
pub static OWNER: AtomicBool = AtomicBool::new(false);
pub fn start(app: AppHandle) {
    let (tx, rx) = mpsc::channel::<(u32, bool)>();
    if !win::install(tx) {
        return;
    }
    std::thread::spawn(move || {
        let mut hold = Hold::default();
        loop {
            let event = rx.recv_timeout(Duration::from_millis(25));
            let now = Instant::now();
            let cue = match event {
                Ok((vk, down)) => hold.key(vk, down, now).or_else(|| hold.tick(now)),
                Err(mpsc::RecvTimeoutError::Timeout) => hold.tick(now),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            };
            // Switched off: never start, but always let a started hold finish.
            let allowed = |c: &Cue| {
                !matches!(c, Cue::Ready | Cue::Listen | Cue::Type)
                    || ENABLED.load(Ordering::Relaxed)
            };
            if let Some(cue) = cue.filter(allowed) {
                crate::overlay::companion_cue(&app, cue);
            }
            super::hit::tick();
            super::focus::tick();
        }
    });
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::sync::mpsc::Sender;
    use std::sync::{Mutex, OnceLock};

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Point,
    }
    /// KBDLLHOOKSTRUCT.
    #[repr(C)]
    struct KbdLl {
        vk: u32,
        _scan: u32,
        flags: u32,
        _time: u32,
        _extra: usize,
    }
    type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowsHookExW(id: i32, f: HookProc, hmod: *mut c_void, tid: u32) -> *mut c_void;
        fn CallNextHookEx(h: *mut c_void, code: i32, w: usize, l: isize) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(attrs: *mut c_void, owned: i32, name: *const u16) -> *mut c_void;
        fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    }
    const WH_KEYBOARD_LL: i32 = 13;
    const LLKHF_INJECTED: u32 = 0x10;

    static TX: OnceLock<Mutex<Sender<(u32, bool)>>> = OnceLock::new();

    /// SAFETY: Windows calls this with `lparam` pointing at a live
    /// KBDLLHOOKSTRUCT for `code >= 0`; we read it, hand it off without
    /// blocking, and always chain to the next hook.
    unsafe extern "system" fn keyboard(code: i32, wparam: usize, lparam: isize) -> isize {
        if code >= 0 {
            let key = unsafe { &*(lparam as *const KbdLl) };
            let down = matches!(wparam, 0x100 | 0x104); // WM_(SYS)KEYDOWN
            let up = matches!(wparam, 0x101 | 0x105); // WM_(SYS)KEYUP
            if key.flags & LLKHF_INJECTED == 0 && (down || up) {
                if let Some(tx) = TX.get().and_then(|tx| tx.lock().ok()) {
                    let _ = tx.send((key.vk, down));
                }
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    /// One hook thread for the App's life (a hook needs a message loop).
    pub(super) fn install(tx: Sender<(u32, bool)>) -> bool {
        if TX.set(Mutex::new(tx)).is_err() {
            return false;
        }
        std::thread::spawn(|| {
            // One Regent owns hold to talk: two (an installed App and a dev
            // build) each heard the chord and sent the question twice, the
            // second cutting the first off. A later one waits its turn and
            // takes over when the owner quits (Windows frees its mutex).
            let name: Vec<u16> = "Local\\RegentHoldToTalk\0".encode_utf16().collect();
            // SAFETY: a module-less low-level hook on this thread, kept alive by
            // the message loop below for the life of the process; the mutex
            // handle is never closed, so this thread owns it until exit.
            unsafe {
                let owner = CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr());
                if !owner.is_null() {
                    WaitForSingleObject(owner, u32::MAX);
                }
                if SetWindowsHookExW(WH_KEYBOARD_LL, keyboard, std::ptr::null_mut(), 0).is_null() {
                    eprintln!("[companion] keyboard hook failed; hold to talk is off");
                    return;
                }
                super::OWNER.store(true, super::Ordering::Relaxed);
                let mut msg = std::mem::zeroed::<Msg>();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
            }
        });
        true
    }
}

#[cfg(not(windows))]
mod win {
    pub(super) fn install(_tx: std::sync::mpsc::Sender<(u32, bool)>) -> bool {
        false
    }
}
