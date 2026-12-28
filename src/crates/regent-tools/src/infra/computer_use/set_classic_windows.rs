//! Controls of ordinary, older Windows programs, which tell UI Automation less
//! than a web page does: a slider, a date field, what either reads.

use super::*;
use crate::domain::values::number;
use windows::Win32::UI::Accessibility::IUIAutomationLegacyIAccessiblePattern;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

pub(super) fn class(control: &Element) -> String {
    let class = unsafe { control.CurrentClassName() };
    class.map(|c| c.to_string()).unwrap_or_default()
}

pub(super) fn is_date(control: &Element) -> bool {
    class(control).contains("SysDateTimePick32")
}

pub(super) fn is_slider(control: &Element) -> bool {
    class(control).contains("msctls_trackbar32")
}

/// A text box of Windows' own, or one built on it.
pub(in super::super::super) fn is_text_box(control: &Element) -> bool {
    class(control).to_uppercase().contains("EDIT")
}

/// Selects letters `from` up to `to` (-1: to the end) in such a box.
pub(in super::super::super) fn select(control: &Element, from: usize, to: isize) {
    const EM_SETSEL: u32 = 0xB1;
    const EM_SCROLLCARET: u32 = 0xB7;
    if let Ok(window) = unsafe { control.CurrentNativeWindowHandle() } {
        for (message, from, to) in [(EM_SETSEL, from, to), (EM_SCROLLCARET, 0, 0)] {
            ask(window.0, message, from, to);
        }
    }
}

/// Its text as a screen reader of old gets it.
pub(super) fn legacy_value(control: &Element) -> Option<String> {
    let old = pattern::<IUIAutomationLegacyIAccessiblePattern>(
        control,
        uia::UIA_LegacyIAccessiblePatternId,
    )?;
    let value = unsafe { old.CurrentValue() }.ok()?.to_string();
    (!value.is_empty()).then_some(value)
}

/// `WM_USER` messages that only carry numbers, so they reach another program.
const GET: u32 = wm::WM_USER;
const LEAST: u32 = wm::WM_USER + 1;
const MOST: u32 = wm::WM_USER + 2;
const MOVE: u32 = wm::WM_USER + 5;
/// "The user let go of it here", for the program around it.
const LET_GO: usize = 4;
const WAITS_MS: u32 = 500;

fn ask(to: *mut std::ffi::c_void, message: u32, w: usize, l: isize) -> Option<i32> {
    let mut answer = 0usize;
    // SAFETY: numbers only; a window that hangs is given up on.
    let sent = unsafe {
        wm::SendMessageTimeoutW(
            to,
            message,
            w,
            l,
            wm::SMTO_ABORTIFHUNG,
            WAITS_MS,
            &mut answer,
        )
    };
    (sent != 0).then_some(answer as i32)
}

pub(super) fn slide(control: &Element, value: &str) -> Told<Left> {
    let window = unsafe { control.CurrentNativeWindowHandle() }?.0;
    let (Some(least), Some(most)) = (ask(window, LEAST, 0, 0), ask(window, MOST, 0, 0)) else {
        return Ok(Err(
            "it doesn't answer: click it and use the arrow keys".into()
        ));
    };
    let Some(to) = number(value, least.into(), most.into()) else {
        return Ok(Err(format!("it takes a number from {least} to {most}")));
    };
    let to = to.round() as i32;
    if !(least..=most).contains(&to) {
        return Ok(Err(format!("it only goes from {least} to {most}")));
    }
    // SAFETY: plain lookups on a window that just answered.
    let (parent, upright) = unsafe {
        let style = wm::GetWindowLongW(window, wm::GWL_STYLE);
        (wm::GetParent(window), style & 2 != 0)
    };
    ask(window, MOVE, 1, to as isize);
    let scrolled = if upright {
        wm::WM_VSCROLL
    } else {
        wm::WM_HSCROLL
    };
    ask(
        parent,
        scrolled,
        LET_GO | (to as u16 as usize) << 16,
        window as isize,
    );
    Ok(match ask(window, GET, 0, 0) {
        Some(now) if now == to => Ok(Left::Nothing(format!("{now} ({least} to {most})"))),
        now => Err(format!(
            "it stayed at {now:?}: click it and use the arrow keys"
        )),
    })
}

/// How this computer writes a date: "M/d/yyyy".
pub(super) fn short_date() -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocaleInfoEx(name: *const u16, kind: u32, text: *mut u16, size: i32) -> i32;
    }
    const SHORT_DATE: u32 = 0x1f;
    let mut text = [0u16; 80];
    // SAFETY: null is the user's own; at most `size` letters are written.
    let long = unsafe { GetLocaleInfoEx(std::ptr::null(), SHORT_DATE, text.as_mut_ptr(), 80) };
    String::from_utf16_lossy(&text[..long.saturating_sub(1).max(0) as usize])
}
