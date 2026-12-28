//! "Never act on Regent's own window", for every backend: input sent to
//! whatever had focus, with Regent's chat box in front, is how the
//! runaway-typing incident fed itself (blind audit 2026-10-17).

use super::{Action, keys, windows};
use crate::domain::instant::{InstantCommand, instant_anywhere, instant_command};
use crate::domain::irreversible::Focus;
use crate::domain::pointing::Rect;
use async_trait::async_trait;

/// Why `action` must not run with `foreground` (a process name) in front, or
/// `None`. Only input that lands wherever focus is: the mouse and keyboard.
/// Window and tab actions address their target by id and stay allowed.
pub(super) fn refusal(action: &Action, foreground: Option<&str>) -> Option<String> {
    let name = foreground?;
    // The volume and the music are nobody's window.
    if matches!(action, Action::Key { combo, .. } if keys::everywhere(combo)) {
        return None;
    }
    (lands_on_focus(action) && is_regent(name)).then(|| {
        format!(
            "refusing: Regent's own window ({name}) is in the foreground; the agent must not \
             act on its own app. Call focus_window on the target first."
        )
    })
}

/// Whether `action` goes to whatever is in front, not to a window it names.
pub(super) fn lands_on_focus(action: &Action) -> bool {
    matches!(
        action,
        Action::Click { .. }
            | Action::Scroll { .. }
            | Action::Drag { .. }
            | Action::Trace { .. }
            | Action::Set { .. }
            | Action::Type { .. }
            | Action::Key { .. }
    )
}

/// Something on the screen, by the name a screen reader gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Thing {
    pub(super) name: String,
    /// A button or a link, not a file, a tab or a page.
    pub(super) pressed: bool,
}

/// The window in front, asked at the moment of a click.
#[async_trait]
pub(super) trait Front: Send + Sync {
    /// Its handle, 0 when it can't be told.
    fn window(&self) -> isize;
    /// See [`process_name`].
    fn process(&self) -> Option<String>;
    /// Whether the window at screen point `(x, y)` is the one in front (or
    /// owned by it, as a menu or list that dropped from it is), or the
    /// taskbar. `None` when that can't be told.
    fn holds_point(&self, x: i32, y: i32) -> Option<bool>;
    /// The title of a window; empty when it has none.
    fn title(&self, _window: isize) -> String {
        String::new()
    }
    /// The window called `name`, else the one in front (see `windows`).
    fn find_window(&self, _: Option<&str>, _: windows::For) -> Result<windows::Found, String> {
        Err("needs window_id from list_windows".into())
    }
    /// Where the user's mouse is.
    fn mouse(&self) -> Option<(i32, i32)> {
        None
    }
    /// What is at a point. `None` when it can't be told.
    async fn thing_at(&self, _x: i32, _y: i32) -> Option<Thing> {
        None
    }
    /// Whether a button there says that its menu or list is open.
    async fn is_open(&self, _x: i32, _y: i32) -> bool {
        false
    }
    /// Where keys go. `None` when it can't be told.
    async fn focus(&self) -> Option<Focus> {
        None
    }
    /// What the box is called that has the keyboard, and where it is.
    async fn keyboard(&self) -> Option<(String, Rect)> {
        None
    }
    /// What the box with the keyboard offers to what was typed: a list that
    /// dropped from it. `None` when it is no box that does.
    async fn offers(&self) -> Option<Vec<String>> {
        None
    }
    /// The last `most` characters before the caret. `None` when they can't be
    /// read, or are a password.
    async fn written(&self, _most: usize) -> Option<String> {
        None
    }
    /// The text that is selected where keys go, and what stands behind it.
    async fn chosen(&self) -> Option<(String, String)> {
        None
    }
    /// Selects `words` in a text box of the window in front.
    async fn choose(&self, _words: &str) -> Result<(), String> {
        Err("replace needs Windows: select the words yourself, then type".into())
    }
}

/// The real thing.
pub(super) struct Os;

#[async_trait]
impl Front for Os {
    fn window(&self) -> isize {
        imp::front()
    }
    fn process(&self) -> Option<String> {
        process_name()
    }
    fn holds_point(&self, x: i32, y: i32) -> Option<bool> {
        imp::holds_point(x, y)
    }
    fn title(&self, window: isize) -> String {
        imp::title_of(window)
    }
    fn find_window(
        &self,
        name: Option<&str>,
        what: windows::For,
    ) -> Result<windows::Found, String> {
        windows::wanted(name, what)
    }
    fn mouse(&self) -> Option<(i32, i32)> {
        crate::infra::screen::capture::cursor_position()
    }
    #[cfg(windows)]
    async fn thing_at(&self, x: i32, y: i32) -> Option<Thing> {
        named::thing_at(x, y).await
    }
    #[cfg(windows)]
    async fn is_open(&self, x: i32, y: i32) -> bool {
        let popups = !imp::popups_of(imp::front()).is_empty();
        popups && named::is_open(x, y).await
    }
    #[cfg(windows)]
    async fn focus(&self) -> Option<Focus> {
        named::focus().await
    }
    #[cfg(windows)]
    async fn keyboard(&self) -> Option<(String, Rect)> {
        named::keyboard().await
    }
    #[cfg(windows)]
    async fn offers(&self) -> Option<Vec<String>> {
        offers::offers().await
    }
    #[cfg(windows)]
    async fn written(&self, most: usize) -> Option<String> {
        named::written(most).await
    }
    #[cfg(windows)]
    async fn chosen(&self) -> Option<(String, String)> {
        named::chosen().await
    }
    #[cfg(windows)]
    async fn choose(&self, words: &str) -> Result<(), String> {
        super::choose::choose(words).await
    }
}

#[cfg(windows)]
#[path = "named_windows.rs"]
pub(super) mod named;
#[cfg(windows)]
#[path = "offers_windows.rs"]
mod offers;

/// The executable name (no extension) of the process that owns the
/// foreground window. `None` off Windows or when it can't be read.
pub(super) fn process_name() -> Option<String> {
    imp::process_of(imp::front())
}

/// What shows at a screen point: whether its window is the one in front, and
/// `None` for a window of Regent's own.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn shows_at(x: i32, y: i32) -> Option<bool> {
    let window = imp::window_at(x, y);
    let regents = imp::process_of(window).is_some_and(|name| is_regent(&name));
    (!regents).then(|| window != 0 && window == imp::owner_of(imp::front()))
}

/// The instant command `heard` is, for the app in front. With Regent's own
/// window there, or one whose app can't be told, only what goes to no window
/// or to one it names.
pub(super) fn instant_in(heard: &str, front: Option<String>) -> Option<InstantCommand> {
    match front.filter(|name| !is_regent(name)) {
        Some(front) => instant_command(heard, &front),
        None => instant_anywhere(heard),
    }
}

/// See [`Front::holds_point`].
pub(super) fn holds_point(x: i32, y: i32) -> Option<bool> {
    imp::holds_point(x, y)
}

/// The window a dialog or a menu belongs to; an ordinary window is its own.
pub(super) fn owner(window: isize) -> isize {
    imp::owner_of(window)
}

/// See [`process_name`], for any window.
pub(super) fn process(window: isize) -> Option<String> {
    imp::process_of(window)
}

pub(super) fn is_regent(process: &str) -> bool {
    process.to_ascii_lowercase().starts_with("regent")
}

#[cfg(not(windows))]
pub(super) use imp::window_at;
#[cfg(windows)]
pub(crate) use imp::{
    DwmGetWindowAttribute, app_windows, owner_of, popups_of, program_of, title_of, window_at,
};

#[cfg_attr(windows, path = "foreground_windows.rs")]
#[cfg_attr(not(windows), path = "foreground_other.rs")]
mod imp;

#[cfg(test)]
#[path = "tests/foreground.rs"]
mod tests;
