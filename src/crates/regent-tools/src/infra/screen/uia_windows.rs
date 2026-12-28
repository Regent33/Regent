//! Windows UI Automation, asked in this process and kept ready: what things
//! on the screen are called and where they are, in milliseconds. A PowerShell
//! started for each question took 0.6 to 1.5 seconds (measured 2026-12-24).

use crate::infra::screen::capture::aware;
use std::sync::OnceLock;
use std::time::Duration;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoIncrementMTAUsage,
    CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Accessibility::IUIAutomationElement;
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomation2};
use windows::core::{Interface, Result};

/// A program that doesn't answer at all, and one that takes long over it, are
/// given up on after this many milliseconds.
const CONNECTS_MS: u32 = 400;
const ANSWERS_MS: u32 = 1000;
/// How long a question may take before the caller goes on without an answer.
pub(crate) const LIMIT: Duration = Duration::from_millis(1200);
/// SAFETY (both): the object lives in the process's multithreaded apartment,
/// which `ready` keeps for good, and any thread of that may use it.
struct Ready(IUIAutomation);
unsafe impl Send for Ready {}
unsafe impl Sync for Ready {}

fn ready() -> Option<&'static IUIAutomation> {
    static READY: OnceLock<Option<Ready>> = OnceLock::new();
    let make = || -> Result<Ready> {
        // SAFETY: keeps the apartment up; the calls only set wait limits.
        unsafe {
            CoIncrementMTAUsage()?;
            let ui: IUIAutomation2 =
                CoCreateInstance(&uia::CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            // Else a press or a switch first moves the keyboard there, and
            // waits 2 s where Windows refuses that.
            ui.SetAutoSetFocus(false)?;
            ui.SetConnectionTimeout(CONNECTS_MS)?;
            ui.SetTransactionTimeout(ANSWERS_MS)?;
            Ok(Ready(ui.cast()?))
        }
    };
    let ready = READY.get_or_init(|| {
        make()
            .inspect_err(|error| tracing::warn!(%error, "no UI Automation here"))
            .ok()
    });
    ready.as_ref().map(|r| &r.0)
}

/// Runs `work` with COM started on this thread, which Windows' own objects need.
pub(crate) fn in_com<T>(work: impl FnOnce() -> T) -> T {
    // SAFETY: balanced by `CoUninitialize` when it succeeded; every interface
    // made by `work` is dropped before that.
    let entered = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let out = work();
    if entered {
        unsafe { CoUninitialize() };
    }
    out
}

/// Runs `question` on a thread that may wait for another program, for `limit`
/// at most. Positions are in physical pixels. `None`: it couldn't be told.
pub(crate) async fn ask<T: Send + 'static>(
    limit: Duration,
    question: impl FnOnce(&IUIAutomation) -> Result<T> + Send + 'static,
) -> Option<T> {
    let answer = tokio::task::spawn_blocking(move || aware(|| in_com(|| ready().map(question))));
    match tokio::time::timeout(limit, answer).await {
        Ok(Ok(Some(Ok(out)))) => Some(out),
        Ok(Ok(Some(Err(error)))) => {
            tracing::debug!(%error, "UI Automation could not tell");
            None
        }
        _ => None,
    }
}

pub(crate) fn element(ui: &IUIAutomation, window: isize) -> Result<IUIAutomationElement> {
    // SAFETY: a stale handle is an error.
    unsafe { ui.ElementFromHandle(HWND(window as *mut _)) }
}
