//! Which installed browser renders for Regent.

use crate::domain::error::MediaError;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

/// The one that started last: the others aren't tried again.
static GOOD: Mutex<Option<PathBuf>> = Mutex::new(None);

pub(super) fn starts(browser: PathBuf) {
    *GOOD.lock().unwrap_or_else(PoisonError::into_inner) = Some(browser);
}

/// The installed browsers, the one that is known to start first:
/// `REGENT_CHROMIUM_PATH` alone, else those of the usual places that exist (same
/// list as the CLI's `browser.ts`). Never none.
pub(super) fn browsers() -> Result<Vec<PathBuf>, MediaError> {
    if let Ok(path) = std::env::var("REGENT_CHROMIUM_PATH")
        && !path.is_empty()
    {
        let p = PathBuf::from(&path);
        return if p.exists() {
            Ok(vec![p])
        } else {
            Err(MediaError::Browser(format!(
                "REGENT_CHROMIUM_PATH does not exist: {path}"
            )))
        };
    }
    let good = GOOD.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let mut found: Vec<PathBuf> = candidates().into_iter().filter(|c| c.exists()).collect();
    found.sort_by_key(|one| Some(one) != good.as_ref());
    match found.is_empty() {
        false => Ok(found),
        true => Err(MediaError::Browser(
            "no Chrome, Edge, Brave or Chromium found - install one or set REGENT_CHROMIUM_PATH to \
             a browser executable"
                .into(),
        )),
    }
}

pub fn discover_browser() -> Result<PathBuf, MediaError> {
    browsers().map(|mut found| found.remove(0))
}

fn candidates() -> Vec<PathBuf> {
    if cfg!(target_os = "windows") {
        let var = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_owned());
        let pf = var("PROGRAMFILES", r"C:\Program Files");
        let x86 = var("PROGRAMFILES(X86)", r"C:\Program Files (x86)");
        let local = var("LOCALAPPDATA", &pf);
        [
            format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
            format!(r"{x86}\Google\Chrome\Application\chrome.exe"),
            format!(r"{local}\Google\Chrome\Application\chrome.exe"),
            format!(r"{x86}\Microsoft\Edge\Application\msedge.exe"),
            format!(r"{pf}\Microsoft\Edge\Application\msedge.exe"),
            format!(r"{pf}\BraveSoftware\Brave-Browser\Application\brave.exe"),
            format!(r"{local}\BraveSoftware\Brave-Browser\Application\brave.exe"),
        ]
        .map(PathBuf::from)
        .to_vec()
    } else if cfg!(target_os = "macos") {
        [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ]
        .map(PathBuf::from)
        .to_vec()
    } else {
        [
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/brave-browser",
            "/snap/bin/chromium",
        ]
        .map(PathBuf::from)
        .to_vec()
    }
}
