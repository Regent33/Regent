//! Longer text goes into a text box in one piece, through the clipboard: letter
//! by letter an app can drop some, indent a line once more or send a message at
//! its first line break. What was copied before is put back; when that can't be
//! done to the letter, the clipboard isn't touched and the text is typed.

use super::foreground::named::{focus, written};
use super::plan::{TYPE_CHUNK, plan, typed};
use super::{Action, native};
use crate::domain::reads_instead;
use std::time::Duration;
use tokio::time::Instant;

#[path = "clipboard_windows.rs"]
mod clipboard;

/// Some boxes make a file of what is longer than this.
const MOST: usize = 4000;
/// An app reads the clipboard a moment after it was told to.
const TAKEN: Duration = Duration::from_millis(600);
const AT_LEAST: Duration = Duration::from_millis(120);
const EVERY: Duration = Duration::from_millis(25);

/// What of `text` to paste, and what comes after it: the last Enter is a key.
fn parts(text: &str) -> Option<(&str, &str)> {
    let body = text.trim_end_matches(['\r', '\n']);
    let long = body.chars().count();
    let fits = long > TYPE_CHUNK || body.contains('\n');
    (fits && long <= MOST).then(|| (body, &text[body.len()..]))
}

/// Whether `text` was pasted. `Err` once it can't be typed any more either.
pub(super) async fn instead(text: &str, front: isize) -> Result<bool, String> {
    let Some((body, after)) = parts(text) else {
        return Ok(false);
    };
    if !focus().await.is_some_and(|f| f.text && !f.password) {
        return Ok(false);
    }
    let (combo, hold_ms) = ("ctrl+v".to_owned(), 0);
    let paste = plan(&Action::Key { combo, hold_ms }, (0, 0), None)?;
    // A program may take a moment to hand over what was copied from it.
    let lent = body.to_owned();
    let lent = tokio::task::spawn_blocking(move || clipboard::lend(&lent)).await;
    let Ok(Some(lent)) = lent else {
        return Ok(false);
    };
    if native::front() != front {
        return Err("nothing was typed: another window took the foreground".into());
    }
    native::send(&paste.batches.concat())?;
    let began = Instant::now();
    while began.elapsed() < TAKEN {
        tokio::time::sleep(EVERY).await;
        let arrived = match written(body.chars().count() + TYPE_CHUNK).await {
            Some(before) => !before.is_empty() && reads_instead(body, &before).is_none(),
            None => false,
        };
        if arrived && began.elapsed() >= AT_LEAST {
            break;
        }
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
