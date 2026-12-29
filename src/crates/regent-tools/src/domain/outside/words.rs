//! Whether two texts share their words. Split from `outside.rs` (file-size
//! rule).

use super::lists::{FILLER, ORDERS, PLAIN, SMALL, TURNS, TURNS_IN};
use std::collections::{BTreeSet, HashSet};

/// How many messages in a row may together have asked for one thing: "remind
/// me about the report", "when?", "tomorrow at nine".
const ASKED_WITHIN: usize = 3;

/// Whether `text` is a fact the owner said: all but two of its words are
/// theirs, neither of the two is an order, and so is every address, file and
/// number. A word counts once: repeating their question used to win.
pub(super) fn said_by(said: &str, text: &str) -> bool {
    let Some((known, odd)) = compare(said, &text.to_lowercase()) else {
        return false;
    };
    let orders: HashSet<String> = ORDERS.iter().map(|w| (*w).to_owned()).collect();
    // A word taken apart is no word of theirs.
    let apart = |word: &String| word.chars().count() < 3 && word.is_ascii();
    odd.len() <= 2
        && !odd.iter().any(apart)
        && known > 0
        && known * 10 >= (known + odd.len()) * 6
        && !odd.iter().any(|word| is_known(word, &orders))
}

/// Whether the owner asked for `text` to be done: every word of it is theirs,
/// from a few messages in a row, but for the plain ones.
pub(super) fn asked_for(said: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    let messages: Vec<&str> = said.lines().filter(|line| !line.is_empty()).collect();
    let near = messages.len().clamp(1, ASKED_WITHIN);
    messages.windows(near).any(|near| {
        compare(&near.join(" "), &text).is_some_and(|(known, odd)| {
            known > 0
                && odd.iter().all(|word| PLAIN.contains(&word.as_str()))
                && !near.iter().any(|said| forbids(said, &text))
        })
    })
}

/// Whether `said` speaks about the same thing, and says no to something.
fn forbids(said: &str, text: &str) -> bool {
    let turned = said
        .replace('’', "'")
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .any(|word| TURNS.contains(&word))
        || TURNS_IN.iter().any(|no| said.contains(no));
    let theirs: HashSet<String> = words(said).into_iter().collect();
    turned
        && (exact_parts(text).any(|part| said.contains(part))
            || words(text).iter().any(|word| is_known(word, &theirs)))
}

/// How many of `text`'s words are in `said`, and those that aren't. `None`: an
/// address, a file or a number in it isn't.
fn compare(said: &str, text: &str) -> Option<(usize, Vec<String>)> {
    let theirs: HashSet<&str> = exact_parts(said).collect();
    // The whole of it, or the file's name at the end of a path they gave:
    // "delete C:/work/old" is no leave to delete `C:/work`.
    let named = |part: &str| {
        let end =
            |whole: &&str| (whole.strip_suffix(part)).is_some_and(|w| w.ends_with(['/', '\\']));
        theirs.contains(part) || theirs.iter().any(end)
    };
    if exact_parts(text).any(|part| !named(part)) {
        return None;
    }
    let known: HashSet<String> = words(said).into_iter().collect();
    let asked: BTreeSet<String> = words(text).into_iter().collect();
    let (hits, odd): (Vec<_>, Vec<_>) = asked.into_iter().partition(|w| is_known(w, &known));
    Some((hits.len(), odd))
}

/// What has to match letter for letter: `dana@acme.com`, `C:\work`,
/// `notes.txt`, and the number in `3pm`.
fn exact_parts(text: &str) -> impl Iterator<Item = &str> {
    let names = text
        .split(|c: char| c.is_whitespace() || "\"'()<>,;`".contains(c))
        .map(|word| {
            word.trim_matches(['.', ':', '!', '?'])
                .trim_end_matches(['/', '\\'])
        })
        .filter(|word| {
            word.starts_with(['/', '~'])
                || word.contains(['@', '\\', '.'])
                || word.contains("://")
                || word.get(1..3) == Some(":/")
        });
    let numbers = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|run| !run.is_empty());
    names.chain(numbers)
}

fn is_known(word: &str, known: &HashSet<String>) -> bool {
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    known.contains(word)
        || (word.chars().count() >= 4
            && known.iter().any(|k| {
                k.chars().count() >= 4
                    && (k.starts_with(word)
                        || word.starts_with(k.as_str())
                        || stem(k) == stem(word))
            }))
}

/// The words that count, the small ones too unless they say nothing. Writing
/// without spaces (Chinese, Japanese, Thai) is compared two characters at a time.
pub(super) fn words(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    // The end of `Dana's` and `don't` is no word.
    let mut after = '\0';
    for piece in text.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let run = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
        let ending = ["s", "t", "d", "m", "ll", "re", "ve"].contains(&run);
        let glued = ending && matches!(after, '\'' | '’');
        after = piece.chars().next_back().unwrap_or_default();
        if run.is_empty() || glued {
            continue;
        }
        let letters: Vec<char> = run.chars().collect();
        if letters.iter().any(|c| *c >= '\u{0E00}') {
            if letters.len() == 1 {
                found.push(run.to_owned());
            }
            found.extend(
                letters
                    .windows(2)
                    .map(|pair| pair.iter().collect::<String>()),
            );
        } else if !FILLER.contains(&run) && !SMALL.contains(&run) {
            found.push(run.to_owned());
        }
    }
    found
}
