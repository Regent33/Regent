//! Longer text goes into a text box in one piece, through the clipboard: letter
//! by letter an app can drop some, indent a line once more or send a message at
//! its first line break. What was copied before is put back; when that can't be
//! done to the letter, the clipboard isn't touched and the text is typed.

use super::foreground::named::{focus, written};
use super::plan::{TYPE_CHUNK, plan, typed};
use super::{Action, native};
use crate::domain::reads_instead;
use crate::domain::rich::ending;
use std::time::Duration;
use tokio::time::Instant;

#[path = "clipboard_windows.rs"]
mod clipboard;

/// Some boxes make a file of what is longer than this.
const MOST: usize = 4000;
/// An app reads the clipboard a moment after it was told to.
const TAKEN: Duration = Duration::from_millis(500);
const SETTLES: Duration = Duration::from_millis(20);
const TRIES: usize = 2;
const AT_LEAST: Duration = Duration::from_millis(120);
const EVERY: Duration = Duration::from_millis(25);

/// What of `text` to paste, and what comes after it: the last Enter is a key.
fn parts(text: &str) -> Option<(&str, &str)> {
    let body = text.trim_end_matches(['\r', '\n']);
    let long = body.chars().count();
    let fits = long > TYPE_CHUNK || body.contains('\n');
    (fits && long <= MOST).then(|| (body, &text[body.len()..]))
}

/// Whether `text` was pasted, with its formatting when there is some (`html`).
/// `Err` once it can't be typed any more either.
pub(super) async fn instead(text: &str, html: Option<&str>, front: isize) -> Result<bool, String> {
    let whole = html.map(|_| (text, ""));
    let Some((body, after)) = whole.or_else(|| parts(text)) else {
        return Ok(false);
    };
    let shows = html.map_or(body, |_| ending(body));
    if !focus().await.is_some_and(|f| f.text && !f.password) {
        return Ok(false);
    }
    let (combo, hold_ms) = ("ctrl+v".to_owned(), 0);
    let paste = plan(&Action::Key { combo, hold_ms }, (0, 0), None)?;
    // A program may take a moment to hand over what was copied from it.
    let (plain, html) = (body.to_owned(), html.map(str::to_owned));
    let lent = move || clipboard::lend(&plain, html.as_deref());
    let lent = tokio::task::spawn_blocking(lent).await;
    let Ok(Some(lent)) = lent else {
        return Ok(false);
    };
    if native::front() != front {
        return Err("nothing was typed: another window took the foreground".into());
    }
    // Who watches the clipboard has it open for a moment, and an app that finds
    // it taken pastes nothing: "I've added it" was said of that (2026-12-28).
    let most = body.chars().count() + TYPE_CHUNK;
    let was = written(most).await;
    let mut arrived = false;
    for _ in 0..TRIES {
        tokio::time::sleep(SETTLES).await;
        native::send(&paste.batches.concat())?;
        let began = Instant::now();
        while began.elapsed() < TAKEN && !arrived {
            tokio::time::sleep(EVERY).await;
            arrived = began.elapsed() >= AT_LEAST
                && written(most).await.is_some_and(|before| {
                    !before.is_empty() && reads_instead(shows, &before).is_none()
                });
        }
        // Once more only where nothing at all came of it, and that can be read.
        if arrived || was.is_none() || written(most).await != was {
            arrived = true;
            break;
        }
    }
    if !arrived {
        return Ok(false);
    }
    drop(lent);
    for key in after.replace("\r\n", "\n").chars() {
        native::send(&typed(key))?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_longer_text_is_pasted_and_the_last_enter_is_pressed() {
        assert_eq!(parts("Hello there\n"), None);
        assert_eq!(parts("one\ntwo\n"), Some(("one\ntwo", "\n")));
        let long = "word ".repeat(20);
        assert_eq!(parts(&long), Some((long.as_str(), "")));
        assert_eq!(parts(&"x".repeat(MOST + 1)), None);
    }
}
