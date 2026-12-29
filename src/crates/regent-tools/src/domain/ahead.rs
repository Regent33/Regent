//! Working ahead: what the user has already finished asking for while they
//! are still talking. "Open Notepad and type hello" has said "open Notepad"
//! for good once they are past it.

use super::instant::{BEFORE, bare};

/// Words that lead on to the next request.
const JOINS: &[&str] = &["and", "then", "after", "that"];
/// They may be taking it back, or it hangs on something. Then it waits for
/// the whole sentence, like everything else.
const SECOND_THOUGHTS: &[&str] = &[
    "actually",
    "but",
    "cancel",
    "don't",
    "dont",
    "forget",
    "hold",
    "instead",
    "mean",
    "meant",
    "mind",
    "never",
    "nevermind",
    "no",
    "not",
    "oops",
    "or",
    "rather",
    "scratch",
    "sorry",
    "stop",
    "wait",
];
const CONDITIONS: &[&str] = &["if", "when", "once", "unless", "until", "before"];
/// This many words into the next request, they have moved on.
const MOVED_ON: usize = 2;
const VERBS: &[&str] = &[
    "open", "launch", "start", "go", "take", "pull", "bring", "visit",
];

/// The first of several requests, when `so_far` is well into the next.
#[must_use]
pub fn first_request(so_far: &str) -> Option<String> {
    let words: Vec<&str> = so_far.split_whitespace().collect();
    let ends = |word: &str| word.ends_with([',', '.', ';', '!', '?']);
    // "Hey Regent," is not a request yet.
    let opener = words
        .iter()
        .take_while(|w| BEFORE.contains(&bare(w).as_str()))
        .count();
    let end = (opener + 1..words.len())
        .find(|&i| ends(words[i - 1]) || ["and", "then"].contains(&bare(words[i]).as_str()))?;
    let next: Vec<String> = words[end..]
        .iter()
        .map(|w| bare(w))
        .skip_while(|w| JOINS.contains(&w.as_str()))
        .filter(|w| !w.is_empty())
        .collect();
    let has = |list: &[&str], word: &String| list.contains(&word.as_str());
    let unsure = words.iter().any(|w| has(SECOND_THOUGHTS, &bare(w)))
        || next.first().is_some_and(|w| has(CONDITIONS, w));
    (next.len() >= MOVED_ON && !unsure).then(|| words[..end].join(" "))
}

/// Whether `so_far` can still turn out to open something, so that it is worth
/// listening again before they finish.
#[must_use]
pub fn may_open(so_far: &str) -> bool {
    let words: Vec<String> = so_far.split_whitespace().map(bare).collect();
    let said = words.join(" ");
    let mut rest = said.as_str();
    while let Some(after) = BEFORE.iter().find_map(|b| {
        let after = rest.strip_prefix(b)?;
        (after.is_empty() || after.starts_with(' ')).then_some(after)
    }) {
        rest = after.trim_start();
    }
    let first = rest.split(' ').next().unwrap_or_default();
    // "Can", on the way to "can you".
    let filler = BEFORE.iter().any(|b| b.starts_with(rest));
    filler || VERBS.contains(&first)
}

#[cfg(test)]
#[path = "tests/ahead.rs"]
mod tests;
