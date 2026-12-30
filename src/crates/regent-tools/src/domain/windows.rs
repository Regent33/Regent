//! Which open window a name means: "Chrome", "VS Code", "Gmail".

use super::apps::called;
use super::hidden::{Window, titles};
use super::instant::is_browser;
use super::named::{in_whole_words, same};

/// The windows `name` may mean, front to back. By the program's name first;
/// only when no program is called that, by a name in a window's title.
#[must_use]
pub fn windows_called<'a>(windows: &'a [Window], name: &str) -> Vec<&'a Window> {
    let wanted = same(&called(name));
    if wanted.is_empty() {
        return Vec::new();
    }
    let by_program: Vec<&Window> = windows.iter().filter(|w| runs(w, &wanted)).collect();
    if !by_program.is_empty() {
        return by_program;
    }
    let titled = |w: &&Window| titles(&w.title).any(|part| same(part) == wanted);
    windows.iter().filter(titled).collect()
}

/// Whether the program of this window is the one `wanted` (as `same` gives it).
fn runs(w: &Window, wanted: &str) -> bool {
    [&w.program, &w.about, &called(&w.about)]
        .iter()
        .any(|name| same(name) == wanted)
}

fn is_a_browser(w: &Window) -> bool {
    is_browser(&w.program.to_lowercase())
}

/// The one to bring forward: the frontmost, when all of them are one app's.
#[must_use]
pub fn to_front<'a>(windows: &'a [Window], name: &str) -> Option<&'a Window> {
    let mut found = windows_called(windows, name);
    // To come forward, a part of its title will do: "meeting notes" is
    // "Meeting notes, final.docx - Word".
    if found.is_empty() {
        let named = |w: &&Window| in_whole_words(&w.title, name);
        found = windows.iter().filter(named).collect();
    }
    let first = *found.first()?;
    found
        .iter()
        .all(|w| w.program == first.program)
        .then_some(first)
}

/// What a window is wanted for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum For {
    /// To come forward: the frontmost of an app's windows will do.
    Front,
    /// To be closed or changed: only when it can be no other.
    Change,
    /// For a tab of a certain name: in the browser, when no browser is in front.
    NamedTab,
    /// For the tab they are looking at.
    ThisTab,
}

/// The window that is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub id: isize,
    /// What has the name is the page in this browser, not the browser. To
    /// close that is to close a tab, and none of the others.
    pub page: bool,
}

impl Found {
    #[must_use]
    pub fn window(id: isize) -> Self {
        Self { id, page: false }
    }
}

/// Which of the `open` windows is wanted: the one called `name`, else the one
/// in `front`. Regent's own, the desktop and what the owner hides are not in
/// `open`, so they are never it.
pub fn wanted(
    open: &[Window],
    front: isize,
    name: Option<&str>,
    what: For,
) -> Result<Found, String> {
    let Some(name) = name else {
        let front = open.iter().find(|w| w.id == front);
        let browsers = || open.iter().filter(|w| is_a_browser(w));
        let found = match what {
            For::NamedTab => {
                let here = front.filter(|w| is_a_browser(w));
                here.or_else(|| browsers().next()).or(front)
            }
            // Regent's own window is in front: then there may be only one.
            For::ThisTab if front.is_none() => {
                browsers().next().filter(|_| browsers().count() == 1)
            }
            _ => front,
        };
        return found.map(|w| Found::window(w.id)).ok_or_else(|| {
            "no app window is in front (Regent's own is not one); give name or window_id".into()
        });
    };
    let called = windows_called(open, name);
    let found = match (what, &called[..]) {
        (For::Change, [one]) => Some(*one),
        (For::Change, _) => None,
        _ => to_front(open, name),
    };
    let found = found.map(|w| Found {
        id: w.id,
        page: is_a_browser(w) && !runs(w, &same(&super::apps::called(name))),
    });
    found.ok_or_else(|| {
        let near: Vec<String> = called
            .iter()
            .map(|w| format!("{} ({:?})", w.id, w.title))
            .collect();
        match near.is_empty() {
            true => format!(
                "no open window is called {name:?}; list_windows shows what is open, and for a \
                 tab there is select_tab"
            ),
            false => format!(
                "which window called {name:?}? Give window_id: {}",
                near.join(", ")
            ),
        }
    })
}

#[cfg(test)]
#[path = "tests/windows.rs"]
mod tests;
