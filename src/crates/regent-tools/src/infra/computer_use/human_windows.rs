//! The keyboard and mouse hooks and the emergency-stop hotkey behind `human`.

use super::{estop, note_click, note_held_key, note_human_input};
use std::ffi::c_void;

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
/// KBDLLHOOKSTRUCT: flags at offset 8.
#[repr(C)]
struct KbdLl {
    vk: u32,
    _scan: u32,
    flags: u32,
    _time: u32,
    _extra: usize,
}
/// MSLLHOOKSTRUCT: `mouseData` precedes `flags`, so flags sit at offset 12.
#[repr(C)]
struct MsLl {
    pt: Point,
    _mouse_data: u32,
    flags: u32,
    _time: u32,
    _extra: usize,
}
type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

// Hand-declared rather than a crate: four functions with scalar/pointer
// signatures, and no feature flags to guess at.
#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowsHookExW(id: i32, f: HookProc, hmod: *mut c_void, tid: u32) -> *mut c_void;
    fn CallNextHookEx(h: *mut c_void, code: i32, w: usize, l: isize) -> isize;
    fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
    fn RegisterHotKey(hwnd: *mut c_void, id: i32, mods: u32, vk: u32) -> i32;
    fn GetAsyncKeyState(vk: i32) -> i16;
}

const WH_KEYBOARD_LL: i32 = 13;
const WH_MOUSE_LL: i32 = 14;
const LLKHF_INJECTED: u32 = 0x10;
const LLMHF_INJECTED: u32 = 0x01;
const WM_KEYDOWN: u32 = 0x0100;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_XBUTTONDOWN: u32 = 0x020B;
const WM_HOTKEY: u32 = 0x0312;
const MOD_ALT: u32 = 0x1;
const MOD_CONTROL: u32 = 0x2;
const MOD_SHIFT: u32 = 0x4;
const MOD_NOREPEAT: u32 = 0x4000;
const VK_ESCAPE: u32 = 0x1B;
const ESTOP_ID: i32 = 0x5245; // 'RE'

/// Ctrl, Alt or Shift, plain or by side.
fn is_modifier(vk: u32) -> bool {
    matches!(vk, 0x10..=0x12 | 0xA0..=0xA5)
}

/// Volume and media keys: for the music, not for what Regent works in.
fn is_media(vk: u32) -> bool {
    matches!(vk, 0xAD..=0xB3)
}

fn is_down(vk: i32) -> bool {
    // SAFETY: a plain state query without pointers.
    unsafe { GetAsyncKeyState(vk) < 0 }
}

/// Whether Ctrl, Alt or Shift is down now.
pub(super) fn holding() -> bool {
    (0x10..=0x12).any(is_down)
}

/// Whether this key press finishes the emergency-stop chord. Windows gives a
/// hotkey to one program only, and the App and a call run an engine each, so
/// every engine looks for the chord itself.
fn is_stop(vk: u32, down: impl Fn(i32) -> bool) -> bool {
    vk == VK_ESCAPE && (0x10..=0x12).all(down)
}

/// SAFETY: called by the system on the hook thread with `lparam` pointing
/// at a live KBDLLHOOKSTRUCT for `code >= 0`; we only read its flags and
/// always chain to the next hook.
unsafe extern "system" fn keyboard(code: i32, wparam: usize, lparam: isize) -> isize {
    if code >= 0 && matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let key = unsafe { &*(lparam as *const KbdLl) };
        // Injected ones count too: on-screen keyboards and remote desktops.
        if is_stop(key.vk, is_down) {
            estop();
        }
        match key.vk {
            _ if key.flags & LLKHF_INJECTED != 0 => {}
            vk if is_modifier(vk) => note_held_key(),
            vk if is_media(vk) => {}
            _ => note_human_input(),
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

/// SAFETY: as `keyboard`, with an MSLLHOOKSTRUCT.
unsafe extern "system" fn mouse(code: i32, wparam: usize, lparam: isize) -> isize {
    let is_press = matches!(
        wparam as u32,
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
    );
    if code >= 0 && is_press {
        let press = unsafe { &*(lparam as *const MsLl) };
        if press.flags & LLMHF_INJECTED == 0 {
            note_human_input();
            if wparam as u32 == WM_LBUTTONDOWN {
                note_click(press.pt.x, press.pt.y);
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

pub(super) fn spawn() {
    std::thread::Builder::new()
        .name("regent-human-watch".into())
        .spawn(|| {
            // SAFETY: plain Win32 calls with null module/window handles,
            // which is the documented form for global LL hooks and a
            // thread-owned hotkey. The message loop keeps the hooks alive.
            unsafe {
                let kb = SetWindowsHookExW(WH_KEYBOARD_LL, keyboard, std::ptr::null_mut(), 0);
                let ms = SetWindowsHookExW(WH_MOUSE_LL, mouse, std::ptr::null_mut(), 0);
                if kb.is_null() || ms.is_null() {
                    tracing::warn!("human-input hooks failed to install; user takeover will not pause the agent");
                }
                let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
                // Kept beside the hook: Windows drops a hook that was once too slow.
                let hotkey = RegisterHotKey(std::ptr::null_mut(), ESTOP_ID, mods, VK_ESCAPE) != 0;
                if hotkey || !kb.is_null() {
                    tracing::info!(chord = super::ESTOP_CHORD, hotkey, "emergency stop armed");
                } else {
                    tracing::warn!(chord = super::ESTOP_CHORD, "the emergency stop can't see the keyboard; only Stop in the app cancels the agent");
                }
                let mut msg = Msg {
                    hwnd: std::ptr::null_mut(),
                    message: 0,
                    wparam: 0,
                    lparam: 0,
                    time: 0,
                    pt: Point { x: 0, y: 0 },
                };
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_HOTKEY && msg.wparam as i32 == ESTOP_ID {
                        tracing::warn!("EMERGENCY STOP pressed — cancelling every turn");
                        estop();
                    }
                }
            }
        })
        .map(drop)
        .unwrap_or_else(|e| tracing::warn!(%e, "human-input watcher thread failed to start"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows gives the hotkey to one engine only, and the App and a call
    /// each run their own: the other one has to see the chord itself.
    #[test]
    fn the_stop_is_seen_by_an_engine_that_didnt_get_the_hotkey() {
        let held = |keys: &'static [i32]| move |vk| keys.contains(&vk);
        assert!(is_stop(VK_ESCAPE, held(&[0x10, 0x11, 0x12])));
        assert!(!is_stop(VK_ESCAPE, held(&[0x10, 0x11])), "Task Manager's");
        assert!(!is_stop(VK_ESCAPE, held(&[])));
        assert!(!is_stop(0x41, held(&[0x10, 0x11, 0x12])));
    }

    #[test]
    fn talking_and_the_volume_take_nothing_back_but_a_letter_does() {
        for vk in [0x11, 0x12, 0xA2, 0xA4, 0xA5, 0xA0] {
            assert!(is_modifier(vk), "{vk:x}");
        }
        assert!(is_media(0xAF) && is_media(0xB3));
        for vk in [0x41, 0x28, 0x0D, 0x1B, 0x5B, 0x74] {
            assert!(!is_modifier(vk) && !is_media(vk), "{vk:x}");
        }
    }
}
