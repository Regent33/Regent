//! The Win32 calls behind `open` and `windows`.

use super::title_of;
use crate::domain::settings_pages::SETTINGS;
use crate::infra::screen::uia::in_com;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

const STALE: &str = "window_id is stale or not a visible top-level window; call list_windows again";

/// SAFETY: EnumWindows calls this with the `data` it was given, a live
/// `&mut Vec<isize>` for the length of the call.
unsafe extern "system" fn collect(window: HWND, data: isize) -> i32 {
    // SAFETY: plain lookups on a handle the system just gave.
    let shown = unsafe {
        let style = wm::GetWindowLongW(window, wm::GWL_EXSTYLE) as u32;
        // Tool windows and those that never take focus are not an app's own.
        wm::IsWindowVisible(window) != 0
            && wm::GetWindowTextLengthW(window) > 0
            && style & (wm::WS_EX_TOOLWINDOW | wm::WS_EX_NOACTIVATE) == 0
    };
    if shown {
        // SAFETY: see above.
        unsafe { &mut *(data as *mut Vec<isize>) }.push(window as isize);
    }
    1
}

/// Every window an app shows, by its handle.
pub(super) fn windows() -> Vec<isize> {
    let mut found: Vec<isize> = Vec::new();
    // SAFETY: `collect` only pushes into `found`, which outlives the call.
    unsafe { wm::EnumWindows(Some(collect), &raw mut found as isize) };
    found
}

/// Asks a window to close, as its own X does; its title.
pub(super) fn ask_to_close(window: isize) -> Result<String, String> {
    let title = title_of(window);
    // SAFETY: a posted message carries no pointers; a stale handle fails.
    if !is_shown(window) || unsafe { wm::PostMessageW(window as HWND, wm::WM_CLOSE, 0, 0) } == 0 {
        return Err(STALE.into());
    }
    Ok(title)
}

/// Whether the window is still there to see, minimised or not.
pub(super) fn is_shown(window: isize) -> bool {
    // SAFETY: plain lookups; a stale handle yields 0.
    unsafe { wm::IsWindow(window as HWND) != 0 && wm::IsWindowVisible(window as HWND) != 0 }
}

pub(super) fn resize(window: isize, large: bool) -> Result<(), String> {
    if !is_shown(window) {
        return Err(STALE.into());
    }
    let how = if large {
        wm::SW_MAXIMIZE
    } else {
        wm::SW_MINIMIZE
    };
    // SAFETY: posted to the window's own thread, never waited for.
    unsafe { wm::ShowWindowAsync(window as HWND, how) };
    Ok(())
}

/// Switches a classic tab strip to its tab number `nth`. UI Automation only
/// moves the highlight there: the program isn't told, and its page stays.
pub(super) fn choose_tab(strip: isize, nth: usize) {
    const TCM_SETCURFOCUS: u32 = 0x1330;
    const LIMIT_MS: u32 = 500;
    let strip = strip as HWND;
    // SAFETY: the message carries a number, no pointer; a stale handle fails,
    // and a program that hangs is not waited for.
    unsafe {
        let how = wm::SMTO_ABORTIFHUNG;
        wm::SendMessageTimeoutW(strip, TCM_SETCURFOCUS, nth, 0, how, LIMIT_MS, null_mut());
    }
}

pub(super) fn is_sized(window: isize, large: bool) -> bool {
    // SAFETY: plain lookups; a stale handle yields 0.
    unsafe {
        match large {
            true => wm::IsZoomed(window as HWND) != 0,
            false => wm::IsIconic(window as HWND) != 0,
        }
    }
}

/// Every entry of the Start menu's own list: its name, and the id it starts by.
pub(super) fn installed() -> windows::core::Result<Vec<(String, String)>> {
    in_com(read_installed)
}

fn read_installed() -> windows::core::Result<Vec<(String, String)>> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN,
        SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    };
    // SAFETY: plain calls on live interfaces; each text is freed once read.
    unsafe {
        let folder: IShellItem =
            SHCreateItemFromParsingName(windows::core::w!("shell:AppsFolder"), None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let text = |item: &IShellItem, kind: SIGDN| -> windows::core::Result<String> {
            let text = item.GetDisplayName(kind)?;
            let read = text.to_string().unwrap_or_default();
            CoTaskMemFree(Some(text.as_ptr().cast()));
            Ok(read)
        };
        let mut all = Vec::new();
        let mut one = [None];
        while items.Next(&mut one, None).is_ok() {
            let Some(item) = one[0].take() else { break };
            let name = text(&item, SIGDN_NORMALDISPLAY);
            let id = text(&item, SIGDN_PARENTRELATIVEPARSING);
            all.extend(name.ok().zip(id.ok()));
        }
        Ok(all)
    }
}

/// Starts the app with this id from the Start menu's own folder, or opens a
/// page of Settings. Nothing but these can start this way: no path, no
/// arguments.
pub(super) fn launch(id: &str) -> Result<(), String> {
    let app = match id.starts_with(SETTINGS) {
        true => id.to_owned(),
        false => format!("shell:AppsFolder\\{id}"),
    };
    start(&app)
}

/// Opens `what` as a double click does: one of the above, a file that was
/// checked (`open_file`), or a web address that was (`open_url`).
pub(in crate::infra) fn start(what: &str) -> Result<(), String> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, app) = (wide("open"), wide(what));
    // SAFETY: plain calls with strings that outlive them. Sharing the front
    // window's input queue for a moment lets this process pass on the right
    // to come to the front (see `native::focus`).
    let code = unsafe {
        let theirs = wm::GetWindowThreadProcessId(wm::GetForegroundWindow(), null_mut());
        let mine = GetCurrentThreadId();
        let shared = theirs != 0 && AttachThreadInput(mine, theirs, 1) != 0;
        wm::AllowSetForegroundWindow(wm::ASFW_ANY);
        if shared {
            AttachThreadInput(mine, theirs, 0);
        }
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            app.as_ptr(),
            null(),
            null(),
            wm::SW_SHOWNORMAL,
        ) as isize
    };
    // Up to 32 is an error, as documented.
    match code {
        33.. => Ok(()),
        code => Err(format!("Windows could not start it (error {code})")),
    }
}
