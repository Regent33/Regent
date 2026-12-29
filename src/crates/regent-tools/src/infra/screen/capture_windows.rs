//! The Win32 half of `capture`: enumerate monitors and BitBlt each one, on a
//! thread that is per-monitor-v2 DPI aware so every coordinate is a physical
//! pixel (a 150% laptop next to a 100% monitor maps correctly). Hand-declared
//! like `computer_use/human.rs`: a dozen scalar/pointer signatures, no crate.

use super::{MonitorShot, shots};
use crate::domain::pointing::Rect;
use std::ffi::c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct RectW {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default)]
struct PointW {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: RectW,
    work: RectW,
    flags: u32,
}

#[repr(C)]
#[derive(Default)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_ppm: i32,
    y_ppm: i32,
    clr_used: u32,
    clr_important: u32,
    colors: [u32; 1],
}

type MonitorEnumProc = unsafe extern "system" fn(isize, isize, *mut RectW, isize) -> i32;

#[link(name = "user32")]
unsafe extern "system" {
    fn SetThreadDpiAwarenessContext(ctx: isize) -> isize;
    fn EnumDisplayMonitors(hdc: isize, clip: *const RectW, f: MonitorEnumProc, data: isize) -> i32;
    fn GetMonitorInfoW(hmon: isize, info: *mut MonitorInfo) -> i32;
    fn GetCursorPos(point: *mut PointW) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn CreateCompatibleBitmap(hdc: isize, w: i32, h: i32) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    #[allow(clippy::too_many_arguments)]
    fn BitBlt(
        dst: isize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: isize,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
    fn GetDIBits(
        hdc: isize,
        bmp: isize,
        start: u32,
        n: u32,
        bits: *mut c_void,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn DeleteObject(obj: isize) -> i32;
    fn DeleteDC(hdc: isize) -> i32;
}

const PER_MONITOR_AWARE_V2: isize = -4;
const SRCCOPY: u32 = 0x00CC_0020;
const CAPTUREBLT: u32 = 0x4000_0000;

/// SAFETY: EnumDisplayMonitors calls this with the `data` we passed, a live
/// `&mut Vec<isize>` for the duration of the call.
unsafe extern "system" fn collect(hmon: isize, _: isize, _: *mut RectW, data: isize) -> i32 {
    unsafe { &mut *(data as *mut Vec<isize>) }.push(hmon);
    1
}

/// Runs `f` with this thread per-monitor DPI aware (physical pixels), then
/// restores the thread's previous awareness.
pub(crate) fn aware<T>(f: impl FnOnce() -> T) -> T {
    // SAFETY: changes only this thread's awareness, restored before returning.
    let previous = unsafe { SetThreadDpiAwarenessContext(PER_MONITOR_AWARE_V2) };
    let out = f();
    unsafe { SetThreadDpiAwarenessContext(previous) };
    out
}

pub(super) fn capture(max_width: u32) -> Result<Vec<MonitorShot>, String> {
    aware(|| capture_aware(max_width))
}

pub(super) fn cursor() -> Option<(i32, i32)> {
    let mut point = PointW::default();
    // SAFETY: plain out-parameter.
    let ok = aware(|| unsafe { GetCursorPos(&raw mut point) } != 0);
    ok.then_some((point.x, point.y))
}

/// Every monitor's handle.
pub(in crate::infra::screen) fn monitors() -> Result<Vec<isize>, String> {
    let mut handles: Vec<isize> = Vec::new();
    // SAFETY: `collect` only pushes into `handles`, which outlives the call.
    let ok =
        unsafe { EnumDisplayMonitors(0, std::ptr::null(), collect, &raw mut handles as isize) };
    if ok == 0 || handles.is_empty() {
        return Err("no monitors found".into());
    }
    Ok(handles)
}

fn capture_aware(max_width: u32) -> Result<Vec<MonitorShot>, String> {
    let handles = monitors()?;
    let mut cursor = PointW::default();
    // SAFETY: plain out-parameter.
    let cursor = (unsafe { GetCursorPos(&raw mut cursor) } != 0).then_some((cursor.x, cursor.y));
    let copies = handles
        .iter()
        .zip(1..)
        .map(|(&handle, index)| {
            let bounds = bounds_of(index, handle)?;
            Ok((bounds, grab(bounds, true)?))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut shots = shots(copies, max_width, cursor)?;
    if !shots.iter().any(|s| s.is_cursor_screen) {
        let primary = shots
            .iter()
            .position(|s| s.bounds.x == 0 && s.bounds.y == 0)
            .unwrap_or(0);
        shots[primary].is_cursor_screen = true;
    }
    Ok(shots)
}

/// Where monitor `handle` is, in physical pixels.
pub(in crate::infra::screen) fn bounds_of(index: u32, handle: isize) -> Result<Rect, String> {
    let mut info = MonitorInfo {
        size: size_of::<MonitorInfo>() as u32,
        monitor: RectW::default(),
        work: RectW::default(),
        flags: 0,
    };
    // SAFETY: `info.size` is set as the API requires.
    if unsafe { GetMonitorInfoW(handle, &raw mut info) } == 0 {
        return Err(format!("monitor {index}: no geometry"));
    }
    let r = info.monitor;
    let bounds = Rect {
        x: r.left,
        y: r.top,
        width: r.right - r.left,
        height: r.bottom - r.top,
    };
    if bounds.width <= 0 || bounds.height <= 0 {
        return Err(format!("monitor {index}: empty"));
    }
    Ok(bounds)
}

#[path = "capture_grab.rs"]
mod grabber;
pub(in crate::infra::screen) use grabber::grab;
