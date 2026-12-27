//! Whether two texts share their words. Split from `outside.rs` (file-size
//! rule).

use std::collections::HashSet;

/// Words that say nothing about who wrote a sentence.
const FILLER: &[&str] = &[
    "the", "and", "for", "are", "was", "has", "have", "had", "his", "her", "its", "their", "they",
    "them", "you", "your", "user", "users", "owner", "regent", "that", "this", "with", "from",
    "about", "into", "when", "who", "what", "which", "will", "would", "should", "can", "prefer",
    "prefers", "like", "likes", "want", "wants", "name", "named", "called", "also", "all", "any",
];

/// Whether the owner's own words cover `text`: six in ten of its words, and
/// every address, file and number.
pub(super) fn said_by(said: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    if exact_parts(&text).any(|part| !said.contains(part)) {
        return false;
    }
    let known: HashSet<String> = words(said).into_iter().collect();
    let asked = words(&text);
    let hits = asked.iter().filter(|word| is_known(word, &known)).count();
    !asked.is_empty() && hits * 10 >= asked.len() * 6
}

/// What has to match letter for letter: `dana@acme.com`, `C:\work`,
/// `notes.txt`, and the number in `3pm`.
fn exact_parts(text: &str) -> impl Iterator<Item = &str> {
    let names = text
        .split(|c: char| c.is_whitespace() || "\"'()<>,;`".contains(c))
        .map(|word| word.trim_matches(['.', ':', '!', '?']))
        .filter(|word| {
            word.starts_with(['/', '~']) || word.contains(['@', '\\', '.']) || word.contains("://")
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

/// The words that count. Writing without spaces (Chinese, Japanese, Thai) is
/// compared two characters at a time.
pub(super) fn words(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for run in text.split(|c: char| !c.is_alphanumeric()) {
        let letters: Vec<char> = run.chars().collect();
        if letters.iter().any(|c| *c >= '\u{0E00}') {
            found.extend(
                letters
                    .windows(2)
                    .map(|pair| pair.iter().collect::<String>()),
            );
        } else if letters.len() >= 3 && !FILLER.contains(&run) {
            found.push(run.to_owned());
        }
    }
    found
}
