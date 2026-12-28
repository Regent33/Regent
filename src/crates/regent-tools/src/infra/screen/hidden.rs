//! The apps the owner keeps from Regent (`tools.hidden_apps`), looked up among
//! the windows on the screen right now. Every picture is made by `grab`, which
//! blacks them out before anything else sees a pixel; the name search skips
//! them, and no click or key goes to one.

use crate::domain::hidden::{Window, hidden, shown_parts};
use crate::domain::pointing::Rect;
use std::sync::RwLock;

/// Whether an app can be hidden on this system. Where it can't, no picture is
/// taken while the owner has any on the list.
pub const SUPPORTED: bool = cfg!(windows);

const UNKNOWN: &str = "the owner hides some apps from Regent, and where they are on this screen \
                       can't be told, so it is left alone";

static NAMES: RwLock<Vec<String>> = RwLock::new(Vec::new());

/// The apps to hide from now on, open sessions included.
pub fn hide_apps(names: &[String]) {
    *NAMES.write().unwrap_or_else(|e| e.into_inner()) = names.to_vec();
}

#[must_use]
pub fn hidden_apps() -> Vec<String> {
    NAMES.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Whether a picture of the screen that Regent didn't make itself would show
/// what the owner hid.
pub(crate) fn any() -> bool {
    !hidden_apps().is_empty()
}

/// The windows of hidden apps and those they belong to, by their handle.
pub(crate) fn windows() -> Result<Vec<isize>, String> {
    let names = hidden_apps();
    if names.is_empty() || !SUPPORTED {
        return Ok(Vec::new());
    }
    let windows = imp::windows().ok_or(UNKNOWN)?;
    let gone = hidden(&windows, &names);
    Ok(windows
        .iter()
        .filter(|w| gone.contains(&w.id))
        .flat_map(|w| [w.id, w.owner])
        .collect())
}

/// The windows of apps that the owner lets Regent see, front to back. Not
/// Regent's own, nor one on another desktop.
pub(crate) fn shown() -> Result<Vec<Window>, String> {
    let windows = imp::windows().ok_or("the open windows can't be listed here")?;
    let gone = hidden(&windows, &hidden_apps());
    let apps = |w: &Window| w.id == w.owner && w.rect.width > 0 && app_name(w).is_some();
    Ok(windows
        .iter()
        .filter(|w| apps(w) && !gone.contains(&w.id))
        .cloned()
        .collect())
}

/// The parts of the screen that show a hidden app, in physical pixels.
/// ponytail: a window still shrinking to the taskbar counts as gone, so its
/// last fifth of a second can be caught; wait for the animation if that shows.
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn parts() -> Result<Vec<Rect>, String> {
    let names = hidden_apps();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let windows = imp::windows().ok_or(UNKNOWN)?;
    Ok(shown_parts(&windows, &names))
}

/// The apps with a window open, by name, and whether every one is hidden.
#[must_use]
pub fn open_apps() -> Vec<(String, bool)> {
    let windows = imp::windows().unwrap_or_default();
    apps_in(&windows, &hidden(&windows, &hidden_apps()))
}

fn apps_in(windows: &[Window], gone: &[isize]) -> Vec<(String, bool)> {
    let mut apps: Vec<(String, bool)> = Vec::new();
    let own = |w: &&Window| w.id == w.owner && w.rect.width > 0;
    for w in windows.iter().filter(own) {
        let Some(name) = app_name(w) else { continue };
        let is_hidden = gone.contains(&w.id);
        match apps.iter_mut().find(|(known, _)| known == name) {
            Some((_, all)) => *all &= is_hidden,
            None => apps.push((name.to_owned(), is_hidden)),
        }
    }
    apps.sort_by_key(|(name, _)| name.to_lowercase());
    apps
}

/// What to call a window's app. `None` for Regent itself, for what has no
/// title, and for the desktop and the taskbar.
fn app_name(w: &Window) -> Option<&str> {
    let program = w.program.to_ascii_lowercase();
    if w.title.is_empty() || program.starts_with("regent") {
        return None;
    }
    let name = match program.as_str() {
        "explorer" if w.title == "Program Manager" => return None,
        "textinputhost" | "shellexperiencehost" | "searchhost" | "startmenuexperiencehost" => {
            return None;
        }
        // Windows' frame round a Store app: the app is in the title.
        "applicationframehost" => &w.title,
        _ if w.about.is_empty() => &w.program,
        _ => &w.about,
    };
    Some(name.trim()).filter(|name| !name.is_empty())
}

#[cfg(windows)]
#[path = "hidden_windows.rs"]
mod imp;
#[cfg(not(windows))]
mod imp {
    pub(super) fn windows() -> Option<Vec<super::Window>> {
        None
    }
}

#[cfg(test)]
#[path = "tests/hidden.rs"]
mod tests;
