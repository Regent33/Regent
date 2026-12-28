//! After typing: the box is read back. Letters that never arrived were not
//! noticed before, and the answer said that it was done (2026-12-27).

use super::set::TYPED;
use super::{Action, ComputerBackend, ComputerUseTool};
use crate::domain::entities::ToolContext;
use crate::domain::named::{in_whole_words, same};
use crate::domain::rich::ending;
use crate::domain::{reads_instead, spared, without_ending};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::Instant;

/// An app takes typed letters in one after the other.
const ARRIVES: Duration = Duration::from_millis(400);
const EVERY: Duration = Duration::from_millis(25);
/// A box that offers something does so soon after.
const OFFERS: Duration = Duration::from_millis(350);
/// More than was typed, to show what stands around it.
const AROUND: usize = 40;

/// Keys that go on to another box or cell, or away from this one.
fn leaves(combo: &str) -> bool {
    let all = [
        "tab", "enter", "esc", "alt", "win", "up", "down", "left", "right",
    ];
    all.iter()
        .any(|part| combo.split('+').any(|key| key == *part))
}

impl ComputerUseTool {
    /// Before typing over a word: lets go of what the double click took with it,
    /// and leaves out an ending that stays behind it.
    pub(super) async fn spare_the_end(&self, action: &mut Action, backend: &dyn ComputerBackend) {
        let Action::Type { text, .. } = action else {
            return;
        };
        let (chosen, behind) = self.front.chosen().await.unwrap_or_default();
        text.truncate(without_ending(text, &behind).len());
        for _ in 0..spared(&chosen, text) {
            let back = Action::Key {
                combo: "shift+left".into(),
                hold_ms: 0,
            };
            if backend.act(&back).await.is_err() {
                return;
            }
        }
    }

    /// Keeps track of where words are meant to go, and notes when these don't.
    pub(super) async fn goes_where(&self, action: &Action, aimed: bool, ctx: &ToolContext) {
        let Some(steps) = ctx.steps() else { return };
        steps.wrote(match action {
            Action::Type { text, .. } | Action::Set { value: text, .. } => Some(text),
            _ => None,
        });
        match action {
            Action::Type { text, .. } => {
                if let Some((name, place)) = self.front.keyboard().await {
                    steps.typing(text, &name, &place);
                }
            }
            // Found by its name: known once it is (`Aimed`).
            Action::Click { .. } if aimed => {}
            Action::Click { x, y, .. } => steps.clicked(Some((*x, *y))),
            // These leave the keyboard where it is.
            Action::Key { combo, .. } if !leaves(combo) => {}
            Action::Scroll { .. } | Action::Screenshot => {}
            _ => steps.clicked(None),
        }
    }

    /// The list that what was typed opened, when `action` would go past it: an
    /// address is chosen from it, and it lies over what comes next.
    /// The only contact it offers is taken, as they would: "Ben" is Ben Cruz.
    pub(super) async fn offered(&self, action: &Action, ctx: &ToolContext) -> Option<String> {
        let goes_past = !matches!(action, Action::Key { .. } | Action::Scroll { .. });
        let wrote = ctx.steps()?.written().filter(|_| goes_past)?;
        // A whole address needs no list, nor does what is on it as it stands.
        let whole = |names: &[String]| {
            wrote.contains('@') || names.iter().any(|name| same(name) == same(&wrote))
        };
        let until = Instant::now() + OFFERS;
        loop {
            let names = self.front.offers().await?;
            if whole(&names) {
                return None;
            }
            if let [only] = &names[..]
                && only.contains('@')
                && in_whole_words(only, &wrote)
            {
                return self.take_the_only_one(&wrote).await;
            }
            if !names.is_empty() {
                return Some(format!(
                    "what was typed opened a list to choose from: {}. Take one with set (the \
                     same field, text: its words) or down and enter, or press esc to leave the text as it is, then \
                     go on",
                    names.join("; ")
                ));
            }
            if Instant::now() >= until {
                return None;
            }
            tokio::time::sleep(EVERY).await;
        }
    }

    /// Down and Enter, as a person takes the one suggestion there is. A browser
    /// takes no answer in the first half second of its list, so Enter is pressed
    /// again while the list is there, and never once the box says something else
    /// than what was typed (`wrote`): then it would send the form. `Some`: it
    /// stayed open.
    async fn take_the_only_one(&self, wrote: &str) -> Option<String> {
        const TRIES: usize = 6;
        let press = async |combo: &str| {
            let (combo, hold_ms) = (combo.to_owned(), 0);
            self.backend.act(&Action::Key { combo, hold_ms }).await
        };
        press("down").await.ok()?;
        for _ in 0..TRIES {
            press("enter").await.ok()?;
            tokio::time::sleep(EVERY * 5).await;
            let reads = self.front.written(wrote.chars().count() + AROUND).await;
            let changed = reads.is_some_and(|reads| !reads.trim_end().ends_with(wrote.trim_end()));
            if changed || self.front.offers().await.is_none_or(|left| left.is_empty()) {
                return None;
            }
        }
        Some("the list that typing opened stays open: press esc, or click what you mean".into())
    }

    /// Adds what the box reads, when that isn't what was typed.
    pub(super) async fn read_back(&self, action: &Action, result: &mut Value) {
        let by_hand = |result: &Value| {
            result["note"]
                .as_str()
                .is_some_and(|n| n.starts_with(TYPED))
        };
        let (text, html) = match action {
            Action::Type { text, html } => (text, html),
            Action::Set { value, html, .. } if by_hand(result) => (value, html),
            _ => return,
        };
        let text = html.as_ref().map_or(text.as_str(), |_| ending(text));
        let most = text.chars().count() + AROUND;
        let until = Instant::now() + ARRIVES;
        while let Some(before) = self.front.written(most).await {
            let Some(reads) = reads_instead(text, &before) else {
                return;
            };
            if Instant::now() < until {
                tokio::time::sleep(EVERY).await;
                continue;
            }
            result["box_reads"] = json!(reads);
            result["typed_differs"] = json!(
                "The box doesn't read what was typed: box_reads is its end. A box may write a \
                 number or a date its own way. Anything else: put it right before you go on."
            );
            return;
        }
    }
}

#[cfg(test)]
#[path = "tests/typed.rs"]
mod tests;
