//! Text as a reader sees it, for matching only.
//!
//! An instruction hidden behind fullwidth letters, mathematical bold, Cyrillic
//! or Greek lookalikes, stacked accents or invisible characters reads the same
//! to a model and defeats a substring search. This folds all of them to plain
//! lowercase letters before the search. Never shown, stored or sent on: it
//! would spoil real Russian or Greek text.

use crate::threat::is_invisible_or_control;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Letters that look like the one below them. Lowercase only: the text is
/// lowercased first, so `В` arrives here as `в`.
const LOOKS_LIKE: &str = "аеорсухіјѕһԁԛԝкмтвнґαορτυικεχβηνıɡɑᴀʙᴄᴅᴇɢʜɪᴊᴋʟᴍɴᴏᴘʀᴛᴜᴠᴡʏᴢ";
const PLAIN: &str = "aeopcyxijshdqwkmtbhraoptuikexbnvigaabcdeghijklmnoprtuvwyz";

#[must_use]
pub(crate) fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let seen = text
        .nfkd()
        .filter(|c| !is_combining_mark(*c) && !is_invisible_or_control(*c) && *c != '\u{00AD}')
        .flat_map(char::to_lowercase);
    for c in seen {
        let c = if c.is_ascii() { c } else { plain(c) };
        // "ignore   previous" is "ignore previous". Line ends stay: they end a
        // clause.
        let space = c.is_whitespace() && c != '\n';
        if !(space && folded.ends_with(' ')) {
            folded.push(if space { ' ' } else { c });
        }
    }
    folded
}

fn plain(c: char) -> char {
    LOOKS_LIKE
        .chars()
        .zip(PLAIN.chars())
        .find_map(|(like, plain)| (like == c).then_some(plain))
        .unwrap_or(c)
}

#[cfg(test)]
#[path = "threat_fold_tests.rs"]
mod tests;
