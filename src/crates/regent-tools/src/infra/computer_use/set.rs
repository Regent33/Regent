//! `set`: a field, a list, a slider, a date, a tick box or a switch gets a
//! value, and is read back. Done with keys and places on a picture, a date and
//! a slider took fourteen steps and came out wrong (2026-12-28).

use super::contract::{Action, ClickKind};
use super::input;
use crate::domain::values::holds;
use std::time::Duration;

/// Before a control is read again after a key.
const TAKEN_IN: Duration = Duration::from_millis(90);
/// And at the end, before it is called wrong.
const COMES: Duration = Duration::from_millis(700);
const EVERY: Duration = Duration::from_millis(30);
/// Choices that begin with the same letter are gone through this many times.
const ROUND: usize = 12;

/// What is left to do by hand once the control was found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) enum Left {
    /// Nothing: this is what it reads now.
    Nothing(String),
    /// The keyboard is in it and its text is selected.
    Text,
    /// The keyboard is in a list that goes to what is typed.
    Letters,
    /// The parts of a date or a time, one by one, and all of it as it is kept.
    Parts(Vec<Part>, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) struct Part {
    /// Where to click for it; else it is the next one to the right.
    pub(super) at: Option<(i32, i32)>,
    /// What to type; without it, the other one of two.
    pub(super) text: Option<String>,
}

/// Shown by the note when the text went in as keys, for the read-back.
pub(super) const TYPED: &str = "typed into";

pub(super) async fn run(
    action: &Action,
    target: &str,
    at: Option<(i32, i32)>,
    value: &str,
    pinned: Option<i64>,
) -> Result<String, String> {
    input::target(action, pinned)?;
    let press = |action: Action| async move { input::run(&action, pinned).await };
    match imp::set(target, at, value).await? {
        Left::Nothing(reads) => Ok(format!("{target:?} is now {reads}")),
        Left::Text if value.is_empty() => {
            let gone = Action::Key {
                combo: "delete".into(),
                hold_ms: 0,
            };
            press(gone).await?;
            Ok(format!("{target:?} is now empty"))
        }
        Left::Text => {
            let text = value.to_owned();
            let html = match action {
                Action::Set { html, .. } => html.clone(),
                _ => None,
            };
            let done = press(Action::Type { text, html }).await?;
            Ok(format!("{TYPED} {target:?}: {done}"))
        }
        Left::Letters => {
            let first: String = value.chars().take(1).collect();
            let tries = std::iter::once(value.to_owned());
            for text in tries.chain(std::iter::repeat_n(first, ROUND)) {
                press(Action::typing(text)).await?;
                let reads = reads_soon(target, at, value, TAKEN_IN).await;
                if holds(&reads, value) {
                    return Ok(format!("{target:?} is now {reads}"));
                }
            }
            let reads = imp::reads(target, at).await.unwrap_or_default();
            Err(format!(
                "{target:?} has no {value:?} that keys go to, and now reads {reads:?}: click it \
                 and look at its list"
            ))
        }
        Left::Parts(parts, value) => {
            let key = |combo: &str| Action::Key {
                combo: combo.into(),
                hold_ms: 0,
            };
            for Part { at, text } in parts {
                let kind = ClickKind::LEFT;
                press(match at {
                    Some((x, y)) => Action::Click { x, y, kind },
                    None => key("right"),
                })
                .await?;
                press(match text {
                    Some(text) => Action::typing(text),
                    None => key("up"),
                })
                .await?;
            }
            let until = tokio::time::Instant::now() + COMES;
            while let Some(right) = imp::says_moment(target, at, &value).await {
                if right {
                    return Ok(format!("{target:?} is now {value}"));
                }
                if tokio::time::Instant::now() >= until {
                    break;
                }
                tokio::time::sleep(EVERY).await;
            }
            let reads = reads_soon(target, at, &value, COMES).await;
            match holds(&reads, &value) {
                true => Ok(format!("{target:?} is now {reads}")),
                false => Err(format!(
                    "{target:?} was typed into, but now reads {reads:?}"
                )),
            }
        }
    }
}

/// What the control reads, once that is `value`, or else after `most`: a page
/// takes a key in a moment after it was pressed.
async fn reads_soon(target: &str, at: Option<(i32, i32)>, value: &str, most: Duration) -> String {
    let until = tokio::time::Instant::now() + most;
    loop {
        let reads = imp::reads(target, at).await.unwrap_or_default();
        if holds(&reads, value) || tokio::time::Instant::now() >= until {
            return reads;
        }
        tokio::time::sleep(EVERY).await;
    }
}

#[cfg(windows)]
#[path = "set_windows.rs"]
mod imp;
#[cfg(windows)]
pub(super) use imp::{is_text_box, select};

#[cfg(not(windows))]
mod imp {
    use super::Left;

    pub(super) async fn set(_: &str, _: Option<(i32, i32)>, _: &str) -> Result<Left, String> {
        Err("set needs Windows for now: click it and use the keys".into())
    }
    pub(super) async fn reads(_: &str, _: Option<(i32, i32)>) -> Option<String> {
        None
    }
    pub(super) async fn says_moment(_: &str, _: Option<(i32, i32)>, _: &str) -> Option<bool> {
        None
    }
}
