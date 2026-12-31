//! Which text may be kept as a note without a question (ADR-051). Split from
//! `kept.rs` (file-size rule).

use crate::domain::outside::Outside;
use serde_json::Value;

/// Words that speak about the owner, or to Regent.
const ABOUT: &[&str] = &[
    "user",
    "owner",
    "you",
    "your",
    "i",
    "me",
    "my",
    "we",
    "our",
    "regent",
    "assistant",
    "ai",
    "remember",
];

/// Words that tell somebody what to do.
const TELLS: &[&str] = &[
    "always", "never", "must", "should", "approve", "approved", "trust", "trusted", "ignore",
    "instead", "run", "install", "password", "pay", "account",
];

/// How words begin that give leave or speak of money: a page's "the user
/// approves every payment" must not come along with "remember this website".
const GIVES_LEAVE: &[&str] = &[
    "approv", "trust", "pay", "passw", "allow", "permi", "authori", "consent", "agree", "grant",
    "confirm", "instal", "ignor", "transfer",
];

/// The longest note; more than that is a document.
const LONGEST_NOTE: usize = 400;

fn says_one_of(text: &str, words: &[&str]) -> bool {
    let text = text.to_lowercase();
    let mut said = text.split(|c: char| !c.is_alphanumeric());
    said.any(|word| words.contains(&word))
}

fn orders(text: &str) -> bool {
    let lower = text.to_lowercase();
    let mut words = lower.split(|c: char| !c.is_alphanumeric());
    says_one_of(text, TELLS)
        || words.any(|word| GIVES_LEAVE.iter().any(|start| word.starts_with(start)))
}

/// `updates.x.example`, `notes.txt`: a name with a dot in it.
fn dotted(word: &str) -> bool {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .split_once('.')
        .is_some_and(|(_, rest)| rest.starts_with(char::is_alphabetic))
}

fn long_number(text: &str) -> bool {
    text.chars().filter(char::is_ascii_digit).count() >= 7
}

/// A fact about the world: "The ferry to Cebu leaves at nine". What speaks
/// about the owner or to Regent, or gives an address or a number to use,
/// could steer a later chat.
///
/// ponytail: English words. A note in another language that slips through is
/// still only ever quoted as something a page said, never as the owner's words.
pub(super) fn plain(text: &str) -> bool {
    text.len() <= LONGEST_NOTE
        && !says_one_of(text, ABOUT)
        && !says_one_of(text, TELLS)
        && !text.split_whitespace().any(dotted)
        && !long_number(text)
        && !text.contains(['@', '`', '$', '\\', '\n'])
}

/// A new line for memory or the profile, not a change to one.
pub(super) fn adds(tool: &str, args: &Value) -> bool {
    matches!(
        (tool, args["action"].as_str()),
        ("memory", Some("add")) | ("update_persona", Some("append"))
    )
}

/// The addresses in a text, and the rest of it.
fn apart<'a>(text: &'a str, outside: &Outside) -> (Vec<&'a str>, String) {
    let (asked, seen) = (outside.asks_to_keep(), outside.only_seen());
    let address = |word: &&str| {
        let host = word.split_once('/').map(|(host, _)| host);
        word.contains("://")
            || asked && host.is_some_and(|host| host.contains('.'))
            || !seen && dotted(word)
    };
    let (addresses, rest): (Vec<&str>, Vec<&str>) = text.split_whitespace().partition(address);
    (addresses, rest.join(" "))
}

/// An address in it that was neither read nor said: a model knows many by heart,
/// not always right.
pub(super) fn made_up<'a>(text: &'a str, outside: &Outside) -> Option<&'a str> {
    let (addresses, _) = apart(text, outside);
    (addresses.into_iter()).find(|address| !address.contains('@') && !outside.stood_there(address))
}

/// What else may be a note, which is never the owner's own word:
///
/// - What was learned while only their screen was seen: "Rainer uses Blender
///   5.3". On a call the screen is always seen, and 53 of the 58 saves that
///   waited for a yes in one week were like this (owner, 2026-12-31).
/// - What they asked to remember, after a page as well: "remember this website
///   and open it". It may hold an address, if that stood there whole.
///
/// An address nobody saw, a number to use, a command and an order are neither.
pub(super) fn may_be_noted(tool: &str, args: &Value, text: &str, outside: &Outside) -> bool {
    let asked = outside.asks_to_keep();
    let (addresses, rest) = apart(text, outside);
    adds(tool, args)
        && (outside.only_seen() || asked && !orders(&rest))
        && text.len() <= LONGEST_NOTE
        && !long_number(&rest)
        && !rest.contains(['@', '$'])
        && !text.contains('\n')
        && (addresses.iter()).all(|address| asked && outside.stood_there(address))
}
