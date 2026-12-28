//! What counts as a spoken yes or no to a card. Split from `spoken_answer.rs`
//! (file-size rule).

/// Longer than this, it's a new request, not an answer.
pub(super) const MAX_WORDS: usize = 6;
const YES: &[&str] = &[
    "yes",
    "yeah",
    "yep",
    "yup",
    "sure",
    "ok",
    "okay",
    "allow",
    "allowed",
    "approve",
    "approved",
    "affirmative",
    "go ahead",
    "go for it",
    "do it",
    "please do",
    "of course",
    "oo",
    "opo",
    "sige",
];
/// A plain yes: it outranks the softer "do it" when both appear.
const EXPLICIT_YES: &[&str] = &["yes", "yeah", "yep", "yup", "allow", "approve", "oo", "opo"];
const NO: &[&str] = &[
    "no",
    "nope",
    "nah",
    "deny",
    "denied",
    "don't",
    "dont",
    "do not",
    "stop",
    "cancel",
    "never mind",
    "nevermind",
    "not now",
    "forget it",
    "abort",
    "skip it",
    "don't do it",
    "hindi",
    "huwag",
    "wag",
];

/// Lowercase words, punctuation trimmed (an apostrophe kept: "don't").
pub(crate) fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether the space-padded `said` holds one of `phrases` that is the
/// owner's: at least one of its words is not among `regent`'s, in any form.
fn has(said: &str, phrases: &[&str], regent: &[String]) -> bool {
    phrases.iter().any(|p| {
        said.contains(&format!(" {p} "))
            && p.split(' ')
                .any(|w| !regent.iter().any(|r| form(r) == form(w)))
    })
}

/// One form for a deciding word's variants: Regent's "Allow it?" heard back
/// as "allowed it" is still his word (A7 N1). "Yes" and "yeah" stay apart.
fn form(word: &str) -> &str {
    match word {
        "allows" | "allowed" | "allowing" => "allow",
        "approves" | "approved" => "approve",
        "denies" | "denied" => "deny",
        "ok" => "okay",
        other => other,
    }
}

/// What the caller said, as an answer to a yes-or-no card. `None` when it
/// isn't plainly one or the other.
#[must_use]
pub fn yes_or_no(heard: &str) -> Option<bool> {
    owners_yes_or_no(&words(heard), &[])
}

/// As [`yes_or_no`], counting a yes or no only when the word that decides
/// it is not one `regent` (Regent's recent words) holds: the mic hearing him
/// ask "…Allow it?" or say "Okay, hold on." is not the owner saying yes.
pub(super) fn owners_yes_or_no(heard: &[String], regent: &[String]) -> Option<bool> {
    if heard.is_empty() || heard.len() > MAX_WORDS {
        return None;
    }
    let said = format!(" {} ", heard.join(" "));
    match (has(&said, YES, regent), has(&said, NO, regent)) {
        (true, false) => Some(true),
        // "Don't do it" is a no; "no, yes, allow it" is too mixed to act on.
        (_, true) if !has(&said, EXPLICIT_YES, regent) => Some(false),
        _ => None,
    }
}

/// All there can be in the answer to a question nobody has to answer.
const PLAIN: &[&str] = &[
    "yes",
    "yeah",
    "yep",
    "yup",
    "sure",
    "okay",
    "please",
    "do",
    "go",
    "ahead",
    "of",
    "course",
    "it",
    "that",
    "this",
    "remember",
    "keep",
    "save",
    "no",
    "nope",
    "nah",
    "don't",
    "dont",
    "not",
    "need",
    "now",
    "never",
    "mind",
    "nevermind",
    "thanks",
    "thank",
    "you",
    "regent",
    "oo",
    "opo",
    "po",
    "sige",
    "hindi",
    "huwag",
    "wag",
];

/// As [`owners_yes_or_no`], when nothing but a yes or a no was said: "do it
/// again" and "stop" are requests, and "no idea, what time is it" is one too.
pub(super) fn only_yes_or_no(heard: &[String], regent: &[String]) -> Option<bool> {
    let only = heard.iter().all(|word| PLAIN.contains(&form(word)));
    only.then(|| owners_yes_or_no(heard, regent)).flatten()
}

/// At least 60% of `heard` are Regent's recent words: his own voice back
/// through the mic, at any length and with a word or two misheard.
pub(super) fn mostly_regent(heard: &[String], regent: &[String]) -> bool {
    let his = heard.iter().filter(|w| regent.contains(w)).count();
    !heard.is_empty() && his * 5 >= heard.len() * 3
}
