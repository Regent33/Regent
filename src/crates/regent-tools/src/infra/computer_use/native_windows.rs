//! The Win32 calls behind `input` and `focus_window`.

use super::foreground::{owner, process};
use super::{open_os, title_of, windows};
use crate::infra::screen::capture::aware;
use std::time::Duration;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Input::KeyboardAndMouse as kb;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

#[path = "send_windows.rs"]
mod send;
pub(super) use send::send;

fn handle(window: isize) -> *mut std::ffi::c_void {
    window as *mut std::ffi::c_void
}

/// The window in front; 0 for none.
pub(super) fn front() -> isize {
    // SAFETY: takes nothing and returns a handle or null.
    unsafe { wm::GetForegroundWindow() as isize }
}

/// The process a window belongs to; 0 once the window is gone.
pub(super) fn pid(window: isize) -> u32 {
    let mut pid = 0;
    // SAFETY: a stale handle yields 0; `pid` outlives the call.
    unsafe { wm::GetWindowThreadProcessId(handle(window), &mut pid) };
    pid
}

/// The middle of a window, in physical pixels.
pub(super) fn middle(window: isize) -> (i32, i32) {
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `r` outlives the call; a stale handle leaves it zero.
    aware(|| unsafe { wm::GetWindowRect(handle(window), &mut r) });
    ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

/// The key that types `c` on the user's own layout, and whether it needs Shift.
pub(super) fn char_key(c: char) -> Option<(u8, bool)> {
    let mut units = [0u16; 2];
    let [unit] = c.encode_utf16(&mut units) else {
        return None;
    };
    // SAFETY: a plain lookup; -1 means the layout has no such key.
    let [vk, shift] = unsafe { kb::VkKeyScanW(*unit) }.to_le_bytes();
    (shift <= 1).then_some((vk, shift == 1))
}

/// Counts up each time anything is copied.
pub(super) fn clipboard_changes() -> u32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }
    // SAFETY: a plain lookup; nothing of what was copied is read.
    unsafe { GetClipboardSequenceNumber() }
}

/// Whether the user is holding a mouse button down: a drag of their own.
pub(super) fn mouse_held() -> bool {
    [kb::VK_LBUTTON, kb::VK_RBUTTON, kb::VK_MBUTTON]
        .into_iter()
        // SAFETY: a plain lookup; the sign bit is "down now".
        .any(|vk| unsafe { kb::GetAsyncKeyState(vk.into()) } < 0)
}

/// How a window is asked to come forward: the next one when the one before
/// did nothing. Windows refuses a program the user did not just use.
#[derive(Debug, Clone, Copy)]
enum Way {
    /// Sharing the front window's input queue for the call satisfies that rule
    /// without sending any input. It can't when that window's program is not
    /// Regent's to share with (a console, one run as administrator).
    Shared,
    /// Whoever sent the last input may choose the front window, so an empty
    /// mouse event goes first: it moves and presses nothing. (An Alt tap would
    /// do as well, but it opens the target's menu, which ate the first ten
    /// typed characters in Notepad.)
    LastInput,
    /// What Alt + Tab does.
    Switched,
}

/// Bring `window` to the front and make sure of it, returning its title:
/// `SetForegroundWindow` says yes without focusing.
pub(super) async fn focus(window: i64) -> Result<String, String> {
    let window = window as isize;
    for (way, wait) in [
        (Way::Shared, 250),
        (Way::LastInput, 250),
        (Way::Switched, 500),
    ] {
        // Sharing a queue with a hung app can wait on it: never on the runtime.
        let title = tokio::task::spawn_blocking(move || bring_forward(window, way))
            .await
            .map_err(|e| e.to_string())??;
        if windows::until(Duration::from_millis(wait), || is_forward(window)).await {
            return Ok(title);
        }
        let front = front();
        tracing::warn!(?way, front = ?process(front), "a window did not come forward");
    }
    Err("Windows refused to focus the requested window".into())
}

fn is_forward(window: isize) -> bool {
    let front = front();
    // Its own dialog counts; another window of that program doesn't. Some
    // programs put a nameless window of their own in front.
    owner(front) == owner(window)
        || pid(front) == pid(window) && !open_os::windows().contains(&front)
}

fn bring_forward(window: isize, way: Way) -> Result<String, String> {
    let window = handle(window);
    // SAFETY: plain calls on a handle checked first (a stale one fails them),
    // with owned buffers; the queues are unshared again right after.
    unsafe {
        if wm::IsWindow(window) == 0 || wm::IsWindowVisible(window) == 0 {
            return Err(
                "window_id is stale or not a visible top-level window; call \
                        list_windows again"
                    .into(),
            );
        }
        // Only a minimised one: restoring a maximised window would shrink it.
        if wm::IsIconic(window) != 0 {
            wm::ShowWindowAsync(window, wm::SW_RESTORE);
        }
        match way {
            Way::Shared => {
                let front = wm::GetForegroundWindow();
                let theirs = wm::GetWindowThreadProcessId(front, std::ptr::null_mut());
                let mine = GetCurrentThreadId();
                let shared = theirs != 0 && AttachThreadInput(mine, theirs, 1) != 0;
                wm::SetForegroundWindow(window);
                if shared {
                    AttachThreadInput(mine, theirs, 0);
                }
            }
            Way::LastInput => {
                let nothing = kb::INPUT {
                    r#type: kb::INPUT_MOUSE,
                    ..Default::default()
                };
                kb::SendInput(1, &nothing, size_of::<kb::INPUT>() as i32);
                wm::SetForegroundWindow(window);
            }
            Way::Switched => wm::SwitchToThisWindow(window, 1),
        }
    }
    Ok(title_of(window as isize))
}
