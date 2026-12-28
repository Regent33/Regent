//! Butler Point's precise half: things on the screen by the name Windows UI
//! Automation gives them, so the pointer and the click land on a real
//! control's rectangle instead of a guessed pixel. Vision is the fallback.

#[cfg(windows)]
use crate::domain::instant::is_browser;
use crate::domain::named::{Named, Sight, names_in};
use crate::domain::pointing::Candidate;
use crate::domain::pressable::Thing;
#[cfg(windows)]
use crate::domain::pressable::undescribed;
#[cfg(windows)]
use std::sync::atomic::{AtomicIsize, Ordering};
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
const AGAIN: Duration = Duration::from_millis(150);

#[cfg(windows)]
#[path = "uia_windows.rs"]
mod imp;
#[cfg(windows)]
#[path = "uia_pressable.rs"]
mod pressable;
#[cfg(windows)]
#[path = "uia_search.rs"]
mod search;
#[cfg(windows)]
pub(crate) use imp::{LIMIT, ask, element, in_com};
#[cfg(windows)]
pub(crate) use search::with_name;

/// Visible elements named `target`, best guesses included. Empty off Windows
/// or on any failure: the caller falls back to vision.
pub async fn find_named(target: &str) -> Vec<Candidate> {
    let target = target.trim().to_owned();
    if target.is_empty() {
        return Vec::new();
    }
    #[cfg(windows)]
    if let Ok(skip) = super::hidden::windows() {
        let found = ask(LIMIT, move |ui| Ok(search::candidates(ui, &target, &skip))).await;
        return found.unwrap_or_default();
    }
    Vec::new()
}

/// The one thing in the window in front that `target` names ("Save", "the
/// Save button"), when there is no doubt about it: it is there once, and
/// nothing covers it. No picture is needed then.
pub async fn the_one(target: &str) -> Sight<Named> {
    match crate::infra::computer_use::front_to_read() {
        Some(front) => the_one_in(front, target).await,
        None => Sight::Nothing,
    }
}

/// [`the_one`] in a window of the caller's choosing.
pub async fn the_one_in(window: isize, target: &str) -> Sight<Named> {
    let names = names_in(target);
    #[cfg(windows)]
    if !names.is_empty() {
        let look = async |names| {
            let found = ask(LIMIT, move |ui| search::only(ui, window, names)).await;
            found.unwrap_or(Sight::Nothing)
        };
        let began = Instant::now();
        let found = look(names.clone()).await;
        let app = crate::infra::computer_use::program_name(window).unwrap_or_default();
        if found != Sight::Nothing || !is_browser(&app) || began.elapsed() > AGAIN {
            return found;
        }
        // A browser starts describing its page only once somebody asks.
        tokio::time::sleep(AGAIN).await;
        return look(names).await;
    }
    let _ = (names, window);
    Sight::Nothing
}

/// What can be pressed in the window in front and in a menu open over it, for
/// `domain::pressable`. Empty where it can't be told soon enough: a page with
/// thousands of links isn't worth the wait, and its text says as much.
pub async fn pressable() -> Vec<Thing> {
    #[cfg(windows)]
    if let Some(front) = crate::infra::computer_use::front_to_read() {
        const SOON: Duration = Duration::from_millis(400);
        /// Looks taken at a page that says nothing of itself, once for each.
        const LOOKS: usize = 5;
        static ASKED: AtomicIsize = AtomicIsize::new(0);
        let look = async || ask(SOON, move |ui| pressable::all(ui, front)).await;
        let mut found = look().await.unwrap_or_default();
        if undescribed(&found) && ASKED.swap(front, Ordering::Relaxed) != front {
            for _ in 1..LOOKS {
                tokio::time::sleep(AGAIN).await;
                found = look().await.unwrap_or_default();
                if !undescribed(&found) {
                    break;
                }
            }
        }
        return found;
    }
    Vec::new()
}

/// Loads what the first question needs, in the background.
pub(crate) fn start() {
    #[cfg(windows)]
    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
        runtime.spawn(ask(LIMIT, |_| Ok(())));
    }
}

/// Gets ready to be asked about the window in front, while the user is still
/// talking. A browser only starts describing its page once somebody asks.
pub(crate) fn warm() {
    #[cfg(windows)]
    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
        runtime.spawn(the_one("regent is getting ready"));
    }
}

#[cfg(all(test, windows))]
#[path = "tests/uia.rs"]
mod tests;
