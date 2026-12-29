//! `SendInput`: the events of a plan as Windows takes them.

use super::super::contract::Button;
use super::super::keys;
use super::super::plan::Event;
use crate::infra::screen::capture::aware;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as kb;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

const BLOCKED: &str = "Windows blocked the input: the window in front may be running as \
     administrator, or a security prompt is up. Ask the user to do this step.";

pub(in super::super) fn send(events: &[Event]) -> Result<(), String> {
    aware(|| {
        let inputs: Vec<kb::INPUT> = events.iter().map(|e| input(*e)).collect();
        if inputs.is_empty() {
            return Ok(());
        }
        // One call for all of them: Windows lets no real mouse movement in
        // between, so the cursor is back before the user's hand is noticed.
        // SAFETY: a live array of `len` initialised INPUTs of the size stated.
        let sent = unsafe {
            kb::SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<kb::INPUT>() as i32,
            )
        };
        if sent as usize == inputs.len() {
            Ok(())
        } else {
            Err(BLOCKED.into())
        }
    })
}

/// A screen pixel on the 0..65536 scale of the whole desktop that `SendInput`
/// takes, rounded up: Windows rounds down, back to this very pixel.
fn absolute(x: i32, y: i32) -> (i32, i32) {
    let axis = |at: i32, start: i32, size: i32| {
        // SAFETY: plain lookups.
        let (start, size) = unsafe { (wm::GetSystemMetrics(start), wm::GetSystemMetrics(size)) };
        let size = i64::from(size.max(1));
        let at = i64::from(at - start).clamp(0, size - 1);
        ((at * 65536 + size - 1) / size) as i32
    };
    (
        axis(x, wm::SM_XVIRTUALSCREEN, wm::SM_CXVIRTUALSCREEN),
        axis(y, wm::SM_YVIRTUALSCREEN, wm::SM_CYVIRTUALSCREEN),
    )
}

fn swapped() -> bool {
    // SAFETY: a plain lookup.
    unsafe { wm::GetSystemMetrics(wm::SM_SWAPBUTTON) != 0 }
}

/// What presses a button, what lets it go, and which of the side buttons.
fn flags(button: Button) -> (u32, u32, u32) {
    let left = (kb::MOUSEEVENTF_LEFTDOWN, kb::MOUSEEVENTF_LEFTUP, 0);
    let right = (kb::MOUSEEVENTF_RIGHTDOWN, kb::MOUSEEVENTF_RIGHTUP, 0);
    let side = |which: u16| (kb::MOUSEEVENTF_XDOWN, kb::MOUSEEVENTF_XUP, which.into());
    match button {
        // Windows swaps these for a left-handed user, as it does the real ones.
        Button::Left if swapped() => right,
        Button::Right if swapped() => left,
        Button::Left => left,
        Button::Right => right,
        Button::Middle => (kb::MOUSEEVENTF_MIDDLEDOWN, kb::MOUSEEVENTF_MIDDLEUP, 0),
        Button::Back => side(wm::XBUTTON1),
        Button::Forward => side(wm::XBUTTON2),
    }
}

fn input(event: Event) -> kb::INPUT {
    let up = |down: bool| if down { 0 } else { kb::KEYEVENTF_KEYUP };
    let key = |vk: u16, scan: u16, flags: u32| kb::INPUT {
        r#type: kb::INPUT_KEYBOARD,
        Anonymous: kb::INPUT_0 {
            ki: kb::KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let mouse_at = |flags: u32, data: u32, (dx, dy): (i32, i32)| kb::INPUT {
        r#type: kb::INPUT_MOUSE,
        Anonymous: kb::INPUT_0 {
            mi: kb::MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let mouse = |flags: u32, data: u32| mouse_at(flags, data, (0, 0));
    match event {
        Event::Key { vk, down } => {
            let extended = if keys::extended(vk) {
                kb::KEYEVENTF_EXTENDEDKEY
            } else {
                0
            };
            // SAFETY: a plain lookup.
            let scan = unsafe { kb::MapVirtualKeyW(vk.into(), kb::MAPVK_VK_TO_VSC) } as u16;
            key(vk.into(), scan, extended | up(down))
        }
        Event::Unit { unit, down } => key(0, unit, kb::KEYEVENTF_UNICODE | up(down)),
        Event::Button { button, down } => {
            let (press, release, which) = flags(button);
            mouse(if down { press } else { release }, which)
        }
        Event::Wheel { across, notches } => mouse(
            if across {
                kb::MOUSEEVENTF_HWHEEL
            } else {
                kb::MOUSEEVENTF_WHEEL
            },
            (notches * wm::WHEEL_DELTA as i32) as u32,
        ),
        Event::Move { x, y } => mouse_at(
            kb::MOUSEEVENTF_MOVE | kb::MOUSEEVENTF_ABSOLUTE | kb::MOUSEEVENTF_VIRTUALDESK,
            0,
            absolute(x, y),
        ),
    }
}
