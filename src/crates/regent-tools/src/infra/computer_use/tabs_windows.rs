//! The tabs of a window, asked of and switched by Windows UI Automation. No
//! focus is needed for that, and no key is pressed unless a tab has no X.

use super::contract::Action;
use super::{input, native, open_os};
use crate::domain::named::{in_whole_words, same};
use crate::infra::screen::uia::{ask, element};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::UI::Accessibility::{self as uia, IUIAutomation, IUIAutomationElement};
use windows::core::Result;

#[path = "tab_strip_windows.rs"]
mod strip;
use strip::{Tab, choose, strip};

const LIMIT: Duration = Duration::from_millis(1500);
/// How long a tab may take to come forward or to go, and how often that is
/// looked at.
const COMES: Duration = Duration::from_millis(400);
const GOES: Duration = Duration::from_millis(1500);
const EVERY: Duration = Duration::from_millis(30);

/// Which tab `target` means, counted from the left: the current one when it is
/// empty, one of that name, else the only one with those words in its name.
fn pick(tabs: &[Tab], target: &str) -> std::result::Result<usize, String> {
    if target.is_empty() {
        let current = tabs.iter().position(|t| t.current);
        return current.ok_or_else(|| "this window has no tabs".into());
    }
    let wanted = same(target);
    let all = |is: &dyn Fn(&Tab) -> bool| -> Vec<usize> {
        (0..tabs.len()).filter(|i| is(&tabs[*i])).collect()
    };
    let called = all(&|t| same(&t.name) == wanted);
    let found = match called.is_empty() {
        false => called,
        true => all(&|t| in_whole_words(&t.name, target)),
    };
    match found[..] {
        [one] => Ok(one),
        [] => Err(format!("no tab is called {target:?}; list_tabs shows them")),
        _ => {
            let names: Vec<&str> = found.iter().map(|i| tabs[*i].name.as_str()).collect();
            Err(format!("which tab? {}", names.join(" | ")))
        }
    }
}

const NO_ANSWER: &str = "the window did not say what tabs it has; try again";

pub(super) async fn list(window: i64) -> std::result::Result<String, String> {
    let names = ask(LIMIT, move |ui| {
        let tabs = strip(ui, window as isize)?;
        Ok(tabs.into_iter().map(|t| t.name).collect::<Vec<_>>())
    });
    let names = names.await.ok_or(NO_ANSWER)?;
    Ok(serde_json::json!(names).to_string())
}

/// Switches to a tab and brings its window forward.
pub(super) async fn select(window: i64, target: &str) -> std::result::Result<String, String> {
    let target = target.to_owned();
    let done = ask(LIMIT, move |ui| {
        let tabs = strip(ui, window as isize)?;
        let nth = match pick(&tabs, &target) {
            Ok(nth) => nth,
            Err(why) => return Ok(Err(why)),
        };
        let tab = &tabs[nth];
        if !tab.current {
            choose(tab)?;
        }
        // By its place: a page may change its title once it is looked at.
        let began = Instant::now();
        while !strip(ui, window as isize)?
            .get(nth)
            .is_some_and(|t| t.current)
        {
            if began.elapsed() > COMES {
                return Ok(Err(
                    "the window did not switch to that tab; look at it".to_owned()
                ));
            }
            std::thread::sleep(EVERY);
        }
        Ok(Ok(format!("selected tab: {}", tab.name)))
    });
    let note = done.await.ok_or(NO_ANSWER)??;
    native::focus(window).await?;
    Ok(note)
}

/// Presses the button under `root` whose name `says` that it closes. Never
/// another one: a tab that plays sound has a mute button first.
fn press_close(
    ui: &IUIAutomation,
    root: &IUIAutomationElement,
    says: fn(&str) -> bool,
) -> Result<bool> {
    // SAFETY: plain calls on live interfaces.
    unsafe {
        let kind = uia::UIA_ButtonControlTypeId.0.into();
        let button = ui.CreatePropertyCondition(uia::UIA_ControlTypePropertyId, &kind)?;
        let buttons = root.FindAll(uia::TreeScope_Descendants, &button)?;
        for i in 0..buttons.Length()? {
            let button = buttons.GetElement(i)?;
            if says(&button.CurrentName()?.to_string().to_lowercase()) {
                let press = button.GetCurrentPatternAs::<uia::IUIAutomationInvokePattern>(
                    uia::UIA_InvokePatternId,
                )?;
                return press.Invoke().map(|()| true);
            }
        }
        Ok(false)
    }
}

/// Closes a tab by its own X, and makes sure it went.
pub(super) async fn close(window: i64, target: &str) -> std::result::Result<String, String> {
    let target = target.to_owned();
    // The tab and how many there are, set right before the press, or `None` on
    // giving up. Whoever sets it first decides: so nothing is pressed after "it
    // did not close", and a press that is slow to answer isn't taken for none.
    let known: Arc<OnceLock<Option<(String, usize)>>> = Arc::default();
    let told = Arc::clone(&known);
    let pressed = ask(LIMIT, move |ui| {
        let tabs = strip(ui, window as isize)?;
        let tab = match pick(&tabs, &target) {
            Ok(nth) => &tabs[nth],
            Err(why) => return Ok(Err(why)),
        };
        if told.set(Some((tab.name.clone(), tabs.len()))).is_err() {
            return Ok(Err(NO_ANSWER.to_owned()));
        }
        let closes = |name: &str| name.contains("close");
        let mut pressed = press_close(ui, &tab.element, closes).unwrap_or(false);
        if !pressed && !tab.current {
            // Some show the X on the current tab only.
            choose(tab)?;
            std::thread::sleep(EVERY * 3);
            pressed = press_close(ui, &tab.element, closes).unwrap_or(false);
        }
        Ok(Ok(pressed))
    });
    let pressed = pressed.await.unwrap_or(Ok(true))?;
    let _ = known.set(None);
    let (name, before) = known.get().cloned().flatten().ok_or(NO_ANSWER)?;
    if !pressed {
        // No X with a name we know: the shortcut, in this very window.
        native::focus(window).await?;
        let keys = Action::Key {
            combo: "ctrl+w".into(),
            hold_ms: 0,
        };
        input::run(&keys, Some(window)).await?;
    }
    let began = tokio::time::Instant::now();
    while began.elapsed() < GOES {
        if !open_os::is_shown(window as isize) {
            return Ok(format!("closed tab: {name}, the last one of its window"));
        }
        let left = ask(LIMIT, move |ui| Ok(strip(ui, window as isize)?.len())).await;
        if left.is_some_and(|left| left < before) {
            return Ok(format!("closed tab: {name}"));
        }
        tokio::time::sleep(EVERY).await;
    }
    Err("the tab did not close: its page may be asking something first. Look at it.".into())
}

/// Says yes to a browser that asks whether to close all its tabs.
pub(super) async fn close_them_all(window: isize) {
    ask(LIMIT, move |ui| {
        // To the letter: the page has buttons too ("Close all my accounts").
        press_close(ui, &element(ui, window)?, |name| name.trim() == "close all")
    })
    .await;
}
