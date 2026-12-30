//! Where a target is on the screen right now, shared by `point_at` (flies a
//! pointer there) and `computer_use` (clicks there). Text that is written in
//! one place only is read off the screen by the computer itself, exactly and
//! without a model. For the rest, UI Automation (exact, for a control with a
//! name) and one look by the vision model (anything on screen) run side by
//! side, and vision referees: the exact rectangle of a named element or of
//! the words is used where vision lands on it.

use super::point_answer::{Located, located, snap};
use super::point_at::Eyes;
use super::surely::surely;
use super::voice::STILL_ON;
use crate::domain::entities::ToolContext;
use crate::domain::pointing::{display_name, rank_candidates, uia_name};
use crate::domain::reading::{find_phrase, only_place};
use std::time::Duration;

/// How long the computer looks by itself before a picture is sent.
const ALONE: Duration = Duration::from_millis(300);

/// Where `target` is, in physical screen pixels, on a fresh frame of the
/// screen the cursor is on (or `screen`). `name` is its visible text, when it
/// has some.
pub async fn locate(
    eyes: &dyn Eyes,
    target: &str,
    name: Option<&str>,
    screen: Option<u64>,
    ctx: &ToolContext,
) -> Result<Located, String> {
    locate_where(eyes, target, name, screen, ctx, &|_, _| true).await
}

/// Whether a place is one to look at.
type Where<'a> = &'a (dyn Fn(i32, i32) -> bool + Sync);

/// The same, but only where `here` says so: a click goes to the window in front,
/// and "Large" was found in one behind it (2026-12-28).
pub(in crate::infra) async fn locate_where(
    eyes: &dyn Eyes,
    target: &str,
    name: Option<&str>,
    screen: Option<u64>,
    ctx: &ToolContext,
    here: Where<'_>,
) -> Result<Located, String> {
    let known = async {
        match screen {
            None => surely(eyes, target, name).await,
            Some(_) => None,
        }
    };
    let guessed = guess(eyes, target, name, screen, ctx, here);
    tokio::pin!(known, guessed);
    // No picture leaves this computer while it may still find it itself, but
    // a slow window doesn't hold the picture up for long.
    let (hit, over) = match tokio::time::timeout(ALONE, &mut known).await {
        Ok(hit) => (hit, true),
        Err(_) => (None, false),
    };
    if let Some(hit) = hit {
        return Ok(hit);
    }
    tokio::select! {
        biased;
        Some(hit) = &mut known, if !over => Ok(hit),
        found = &mut guessed => found,
    }
}

/// What nothing on this computer settles by itself.
async fn guess(
    eyes: &dyn Eyes,
    target: &str,
    name: Option<&str>,
    screen: Option<u64>,
    ctx: &ToolContext,
    here: Where<'_>,
) -> Result<Located, String> {
    // Both, side by side: UI Automation's rectangles are exact, but its names
    // can belong to hidden or duplicate elements, so vision referees (see
    // `snap`). The slower of the two sets the time.
    let query = uia_name(name, target);
    let words = async {
        let mut words = eyes.words(screen).await;
        words.retain(|w| here(w.rect.x + w.rect.width / 2, w.rect.y + w.rect.height / 2));
        words
    };
    let others = async {
        tokio::join!(
            named(eyes, query, here),
            look(eyes, target, name, screen, ctx)
        )
    };
    tokio::pin!(words, others);
    // Reading takes a fifth of a second, so it is nearly always first, and
    // giving up `others` then calls off the vision request.
    let (words, (mut found, seen)) = tokio::select! {
        biased;
        words = &mut words => {
            if let Some(place) = query.and_then(|p| only_place(&words, p, target)) {
                return Ok(Located::written(&place, query));
            }
            (words, others.await)
        }
        others = &mut others => (words.await, others),
    };
    // Nothing to search by: search by the label vision read off it, so a near
    // miss still snaps to the exact rectangle. Not for a line.
    if query.is_none()
        && let Ok(Located {
            line: None,
            label: Some(label),
            ..
        }) = &seen
    {
        found = named(eyes, uia_name(None, label), here).await;
    }
    let read = seen.as_ref().ok().and_then(|s| s.text.as_deref());
    if let Some(phrase) = query.or(read) {
        let mut places = find_phrase(&words, phrase);
        if places.is_empty() {
            places = read
                .map(|read| find_phrase(&words, read))
                .unwrap_or_default();
        }
        // With nobody to say that this is it, only what can be nothing else is:
        // the field To was sought in a notification, and its "to" was clicked
        // (2026-12-28).
        if seen.is_err() {
            places = only_place(&words, phrase, target).into_iter().collect();
        }
        // An element that merely mentions the words (the whole paragraph)
        // comes after the words themselves.
        let exact = |hit: &Located| {
            hit.label
                .as_ref()
                .is_some_and(|l| l.to_lowercase() == phrase.to_lowercase())
        };
        let at = found
            .iter()
            .position(|hit| !exact(hit))
            .unwrap_or(found.len());
        found.splice(
            at..at,
            places.iter().map(|p| Located::written(p, Some(phrase))),
        );
    }
    snap(found, seen)
}

/// Every element UI Automation finds named like `name`, best first.
async fn named(eyes: &dyn Eyes, name: Option<&str>, here: Where<'_>) -> Vec<Located> {
    let Some(name) = name else {
        return Vec::new();
    };
    let mut found = eyes.find(name).await;
    found.retain(|c| here(c.rect.x + c.rect.width / 2, c.rect.y + c.rect.height / 2));
    rank_candidates(&found, name, eyes.cursor())
        .into_iter()
        .map(|hit| {
            let r = hit.rect;
            Located {
                at: (r.x + r.width / 2, r.y + r.height / 2),
                size: Some((r.width, r.height)),
                line: None,
                label: Some(display_name(&hit.name).to_owned()),
                lines: Vec::new(),
                text: None,
                via: "uia",
                off: false,
            }
        })
        .collect()
}

/// One look at the screen the owner is on (or `screen`). One is enough with a
/// model that grounds well: within 5 px on 9 of 9 real targets, where a weaker
/// one was 224 px off and two more close looks around its guess still left it
/// 62 px off and 15 s slower (measured 2026-10-18).
async fn look(
    eyes: &dyn Eyes,
    target: &str,
    name: Option<&str>,
    screen: Option<u64>,
    ctx: &ToolContext,
) -> Result<Located, String> {
    let shots = eyes.capture().await?;
    let shot = shots
        .iter()
        .find(|s| screen.map_or(s.is_cursor_screen, |n| u64::from(s.index) == n))
        .ok_or("no such screen")?;
    let ground = eyes.ground(shot, target, name, ctx);
    let answer = tokio::time::timeout(eyes.patience(), ground)
        .await
        .map_err(|_| format!("The picture took too long to read. {STILL_ON}"))??;
    // A miss says what is on screen, not whether it is installed: the model
    // once "proved" an app missing that sat in the taskbar.
    located(&answer, shot).ok_or_else(|| {
        format!(
            "could not find \"{target}\" on screen {}. That shows only what is visible now, \
             not whether it is installed: tell the owner you couldn't spot it on screen and \
             ask where it usually is, or try another name it might show as",
            shot.index
        )
    })
}

#[cfg(test)]
#[path = "tests/locate.rs"]
mod tests;
