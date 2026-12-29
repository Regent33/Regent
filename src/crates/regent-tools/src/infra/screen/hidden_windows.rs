//! The Win32 half of `hidden`: every window on the screen, front to back.

use crate::domain::hidden::Window;
use crate::domain::pointing::Rect;
use crate::infra::computer_use::{DwmGetWindowAttribute, owner_of, program_of, title_of};
use crate::infra::screen::capture::aware;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

#[link(name = "version")]
unsafe extern "system" {
    fn GetFileVersionInfoSizeW(file: *const u16, unused: *mut u32) -> u32;
    fn GetFileVersionInfoW(file: *const u16, unused: u32, size: u32, out: *mut c_void) -> i32;
    fn VerQueryValueW(
        block: *const c_void,
        path: *const u16,
        out: *mut *const c_void,
        len: *mut u32,
    ) -> i32;
}
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_CLOAKED: u32 = 14;
/// Windows with one of these may let what is behind them through (a terminal
/// with a see-through background has the last).
const SEE_THROUGH: u32 = wm::WS_EX_LAYERED | wm::WS_EX_TRANSPARENT | wm::WS_EX_NOREDIRECTIONBITMAP;

/// SAFETY: EnumWindows calls this with the `data` it was given, a live
/// `&mut Vec<isize>` for the length of the call.
unsafe extern "system" fn collect(window: HWND, data: isize) -> i32 {
    unsafe { &mut *(data as *mut Vec<isize>) }.push(window as isize);
    1
}

/// Every window an app shows, front to back (the order EnumWindows gives).
/// `None` when they can't be told.
pub(super) fn windows() -> Option<Vec<Window>> {
    let mut found: Vec<isize> = Vec::new();
    // SAFETY: `collect` only pushes into `found`, which outlives the call.
    let ok = unsafe { wm::EnumWindows(Some(collect), &raw mut found as isize) };
    (ok != 0 && !found.is_empty())
        .then(|| aware(|| found.into_iter().filter_map(describe).collect()))
}

/// Where a minimised window is said to be: on no screen, but still a window
/// that could be brought back.
const AWAY: RECT = RECT {
    left: -32000,
    top: -32000,
    right: -31999,
    bottom: -31999,
};

/// `None` for one its app doesn't show. One on another desktop has no size.
fn describe(id: isize) -> Option<Window> {
    let hwnd = id as HWND;
    let mut r = RECT::default();
    let mut cloaked = 0u32;
    // SAFETY: plain queries with owned out-buffers of the stated sizes; a
    // stale handle fails them, which is checked or leaves zero.
    let style = unsafe {
        if wm::IsWindowVisible(hwnd) == 0 {
            return None;
        }
        DwmGetWindowAttribute(id, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        // What it draws, without the invisible border it is dragged by.
        let size = size_of::<RECT>() as u32;
        if cloaked != 0 {
        } else if wm::IsIconic(hwnd) != 0 {
            r = AWAY;
        } else if DwmGetWindowAttribute(id, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), size)
            != 0
            && wm::GetWindowRect(hwnd, &raw mut r) == 0
        {
            return None;
        }
        wm::GetWindowLongW(hwnd, wm::GWL_EXSTYLE) as u32
    };
    let rect = Rect {
        x: r.left,
        y: r.top,
        width: r.right - r.left,
        height: r.bottom - r.top,
    };
    let program = program_of(id);
    let name = |p: &PathBuf| Some(p.file_stem()?.to_string_lossy().into_owned());
    Some(Window {
        id,
        owner: owner_of(id),
        about: program.as_deref().map(about).unwrap_or_default(),
        program: program.as_ref().and_then(name).unwrap_or_default(),
        title: title_of(id),
        rect,
        solid: style & SEE_THROUGH == 0,
    })
}

/// What a program calls itself, read from its file once.
fn about(program: &Path) -> String {
    static KNOWN: Mutex<Option<HashMap<PathBuf, String>>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_default();
    if let Some(name) = known.get(program) {
        return name.clone();
    }
    let name = description(program).unwrap_or_default();
    known.insert(program.to_owned(), name.clone());
    name
}

/// The "File description" of a program, in the first language it is given in.
fn description(program: &Path) -> Option<String> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let file = wide(&program.to_string_lossy());
    // SAFETY: `block` is as large as the first call says it must be and
    // outlives every pointer into it; each length is checked before it is read.
    unsafe {
        let size = GetFileVersionInfoSizeW(file.as_ptr(), std::ptr::null_mut());
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        if GetFileVersionInfoW(file.as_ptr(), 0, size, block.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let query = |path: &str| {
            let (mut out, mut len) = (std::ptr::null(), 0u32);
            let path = wide(path);
            let ok = VerQueryValueW(block.as_ptr().cast(), path.as_ptr(), &mut out, &mut len);
            (ok != 0 && !out.is_null() && len > 0).then_some((out, len))
        };
        let (languages, bytes) = query("\\VarFileInfo\\Translation")?;
        if bytes < 4 {
            return None;
        }
        let [language, page] = languages.cast::<[u16; 2]>().read_unaligned();
        let path = format!("\\StringFileInfo\\{language:04x}{page:04x}\\FileDescription");
        let (text, letters) = query(&path)?;
        let text = std::slice::from_raw_parts(text.cast::<u16>(), letters as usize);
        // Some programs give a length past the end, into the next field:
        // "NVIDIA App\0\0 8 FileVer".
        let text = text.split(|letter| *letter == 0).next().unwrap_or_default();
        Some(String::from_utf16_lossy(text).trim().to_owned())
    }
}
