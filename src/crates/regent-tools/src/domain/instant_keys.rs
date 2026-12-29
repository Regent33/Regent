//! Commands for the keyboard: "type hello", "press enter", "copy", "volume
//! up". Text is typed only where a text box has the keyboard, and what can be
//! checked is, so "Copied." is true.

use super::instant::{BEFORE, InstantCommand, bare, is_browser};
use super::instant_named::command;
use serde_json::json;

/// "Scroll down a bit": the wheel, in the middle of the window.
pub(super) fn scroll(said: &str) -> Option<InstantCommand> {
    let (way, how) = {
        let rest = said.strip_prefix("scroll ")?;
        rest.split_once(' ').unwrap_or((rest, ""))
    };
    let notches = match how {
        "" | "more" | "again" | "further" => 5,
        "a bit" | "a little" | "a little bit" | "a bit more" | "a little more" | "slightly" => 2,
        "a lot" | "a lot more" => 15,
        _ => return None,
    };
    let (direction, done) = match way {
        "down" => ("down", "Scrolled down."),
        "up" => ("up", "Scrolled up."),
        "left" => ("left", "Scrolled left."),
        "right" => ("right", "Scrolled right."),
        _ => return None,
    };
    let args = json!({"action": "scroll", "direction": direction, "amount": notches});
    command(args, done.into())
}

/// Words that begin a task ("type a letter to Ana") or point at something
/// ("type that again"), and no text to write down as it is.
const NOT_TEXT: &[&str] = &[
    "a",
    "an",
    "the",
    "my",
    "your",
    "his",
    "her",
    "our",
    "their",
    "this",
    "that",
    "these",
    "those",
    "it",
    "in",
    "into",
    "out",
    "up",
    "something",
    "some",
    "anything",
    "whatever",
    "what",
    "here",
    "there",
    "me",
    "us",
    "about",
    "for",
    "faster",
    "slower",
];
/// Then there is more to it than the text.
const MORE: &[&str] = &["into", "saying", "asking", "telling", "then", "about"];
const LONGEST_TEXT: usize = 12;
/// After "and", the next thing to do, not the rest of the text.
const NEXT: &[&str] = &[
    "click", "close", "go", "hit", "open", "post", "press", "save", "scroll", "search", "select",
    "send", "submit", "tap", "then",
];
const ENTER: &[&str] = &[
    "and press enter",
    "and hit enter",
    "then press enter",
    "then hit enter",
];

/// "Type good morning and press enter": the words as they were said, where
/// the keyboard is.
pub(super) fn text(heard: &str) -> Option<InstantCommand> {
    let at = heard
        .split_whitespace()
        .find(|w| !BEFORE.iter().any(|b| b.split(' ').any(|b| b == bare(w))))
        .filter(|w| bare(w) == "type")?;
    let from = at.as_ptr() as usize - heard.as_ptr() as usize + at.len();
    let mut text = heard[from..].trim();
    let quoted = |text: &str| {
        let inner = text.strip_prefix(['"', '“'])?.strip_suffix(['"', '”'])?;
        (!inner.contains(['"', '“', '”'])).then(|| inner.to_owned())
    };
    let spoken = |text: &str| text.trim_end_matches(['.', '!']).to_lowercase();
    let enter = ENTER.iter().find(|e| spoken(text).ends_with(*e));
    if let Some(enter) = enter {
        text = text.trim_end_matches(['.', '!']);
        text = text[..text.len() - enter.len()]
            .trim_end()
            .trim_end_matches(',');
    }
    let words: Vec<String> = text.split_whitespace().map(bare).collect();
    let typed = match quoted(text) {
        Some(exact) => exact,
        None => {
            let has = |list: &[&str], w: &String| list.contains(&w.as_str());
            let goes_on = words.windows(2).any(|w| {
                w[0] == "in" && w[1] == "the" || w[0] == "and" && NEXT.contains(&w[1].as_str())
            });
            let task = words.first().is_none_or(|w| has(NOT_TEXT, w))
                || words.iter().any(|w| has(MORE, w))
                || words.last().is_some_and(|w| w == "please" || w == "enter")
                || goes_on;
            if task || words.len() > LONGEST_TEXT {
                return None;
            }
            // Speech is written down with a full stop nobody said.
            text.strip_suffix('.').unwrap_or(text).to_owned()
        }
    };
    let line = if enter.is_some() { "\n" } else { "" };
    let args = json!({"action": "type", "text": format!("{typed}{line}")});
    command(args, "Typed it.".into())
}

/// Keys people name, and what the shortcut parser calls them.
const KEYS: &[(&str, &str)] = &[
    ("enter", "enter"),
    ("return", "enter"),
    ("escape", "esc"),
    ("tab", "tab"),
    ("space", "space"),
    ("space bar", "space"),
    ("backspace", "backspace"),
    ("delete key", "delete"),
    ("down arrow", "down"),
    ("up arrow", "up"),
    ("left arrow", "left"),
    ("right arrow", "right"),
];
const EDITS: &[(&str, &str, &str)] = &[
    ("copy", "ctrl+c", "Copied."),
    ("copy this", "ctrl+c", "Copied."),
    ("copy selection", "ctrl+c", "Copied."),
    ("copy selected text", "ctrl+c", "Copied."),
    ("cut selection", "ctrl+x", "Cut."),
    ("cut selected text", "ctrl+x", "Cut."),
    ("paste", "ctrl+v", "Pasted."),
    ("paste it", "ctrl+v", "Pasted."),
    ("paste here", "ctrl+v", "Pasted."),
    ("paste it here", "ctrl+v", "Pasted."),
    ("select all", "ctrl+a", "Selected everything."),
    ("select everything", "ctrl+a", "Selected everything."),
    ("save file", "ctrl+s", "Saved."),
    ("save this file", "ctrl+s", "Saved."),
    ("save document", "ctrl+s", "Saved."),
    ("save this document", "ctrl+s", "Saved."),
];
/// The same whatever is in front.
const EVERYWHERE: &[(&str, &str, &str)] = &[
    ("next song", "medianext", "Next song."),
    ("next track", "medianext", "Next track."),
    ("skip this song", "medianext", "Next song."),
    ("previous song", "mediaprev", "Previous song."),
    ("previous track", "mediaprev", "Previous track."),
    ("show desktop", "win+d", "Here is the desktop."),
    ("minimize everything", "win+d", "Here is the desktop."),
];

fn press(list: &[(&str, &str, &str)], said: &str) -> Option<InstantCommand> {
    let (_, keys, done) = list.iter().find(|(words, ..)| *words == said)?;
    command(json!({"action": "key", "keys": keys}), (*done).into())
}

pub(super) fn everywhere(said: &str) -> Option<InstantCommand> {
    press(EVERYWHERE, said)
}

fn is_function(key: &str) -> bool {
    let number = key.strip_prefix('f').and_then(|n| n.parse::<u8>().ok());
    number.is_some_and(|n| (1..=12).contains(&n))
}

/// One key as it is held or pressed with others: a letter, "enter", "up".
pub(super) fn key_called(word: &str) -> Option<&str> {
    const ALSO: &[&str] = &["up", "down", "left", "right", "home", "end", "delete"];
    let named = KEYS.iter().find(|(words, _)| *words == word);
    let single = word.len() == 1 && word.as_bytes()[0].is_ascii_alphanumeric();
    named
        .map(|(_, key)| *key)
        .or((single || ALSO.contains(&word) || is_function(word)).then_some(word))
}

/// "Press enter", "copy", "select all", in the app in `front`.
pub(super) fn key(said: &str, front: &str) -> Option<InstantCommand> {
    // A browser's Save asks where to put the page.
    if let Some(mut edit) =
        press(EDITS, said).filter(|e| !(is_browser(front) && e.args["keys"] == "ctrl+s"))
    {
        // "Copy this" right after an answer may mean the answer.
        edit.unclear = true;
        return Some(edit);
    }
    let name = said
        .strip_prefix("press ")
        .or_else(|| said.strip_prefix("hit "))?;
    let short = name.strip_suffix(" key").unwrap_or(name);
    let named = KEYS
        .iter()
        .find(|(words, _)| *words == name || *words == short);
    let keys = named
        .map(|(_, keys)| *keys)
        .or(is_function(short).then_some(short))?;
    command(
        json!({"action": "key", "keys": keys}),
        format!("Pressed {short}."),
    )
}

#[cfg(test)]
#[path = "tests/instant_keys.rs"]
mod tests;
