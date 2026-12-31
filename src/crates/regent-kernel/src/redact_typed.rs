//! Keys that stand in a message a person typed, found before the message goes to
//! a model. Stricter than what a log masks: here a word taken for a key is one
//! the model can't read, so a name in somebody's code must not count.

use crate::redact::secret_prefix;
use crate::redact_names::is_credential_key;
use std::ops::Range;

/// A key is spoken about.
const SPOKEN: &[&str] = &[
    "key",
    "keys",
    "apikey",
    "token",
    "tokens",
    "secret",
    "password",
    "credential",
    "credentials",
];
/// How the keys of well-known services begin, where that alone is too short to
/// be sure of: the rest has to look like a key as well.
const BEGIN: &[&str] = &[
    "BSA",
    "PMAK-",
    "apify_api_",
    "bb_live_",
    "csk-",
    "dop_v1_",
    "fc-",
    "fw_",
    "glc_",
    "glsa_",
    "jina_",
    "msy_",
    "napi_",
    "nfp_",
    "pat-",
    "phc_",
    "phx_",
    "pk_",
    "re_",
    "sk_",
    "sntrys_",
    "sntryu_",
];
/// Shorter than this it is no key a service hands out.
const SHORTEST: usize = 16;
const LONGEST: usize = 4096;

/// Where each key in `text` is.
#[must_use]
pub fn keys_in(text: &str) -> Vec<Range<usize>> {
    let lower = text.to_lowercase();
    // Asked for it, somebody pastes a key and says no more.
    let alone = text.split_whitespace().nth(1).is_none();
    let spoken = alone
        || lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| SPOKEN.contains(&word));
    let mut found = Vec::new();
    // `api_key: abc…`: the name came right before.
    let mut named = false;
    for (start, word) in words(text) {
        let sign = word
            .find(['=', ':'])
            .filter(|at| is_credential_key(&word[..*at]));
        let from = sign.map_or(0, |at| at + 1);
        let value = word[from..].trim_end_matches(['.', '!', '?', ':']);
        let has_name = sign.is_some() || named;
        if is_key(value, has_name, spoken) {
            found.push(start + from..start + from + value.len());
        }
        named = sign.is_some() && value.is_empty();
    }
    found
}

fn is_key(value: &str, named: bool, spoken: bool) -> bool {
    let fits = (SHORTEST..=LONGEST).contains(&value.len())
        && value.bytes().all(|b| b.is_ascii_graphic())
        && !value.contains("://")
        && value.bytes().any(|b| b.is_ascii_digit());
    // A signed token (`eyJ…`) is often shown to be read, and says who it is for.
    let to_read = value.starts_with("eyJ");
    let begins = BEGIN.iter().any(|begin| value.starts_with(begin)) || telegram(value);
    let known = secret_prefix(value).is_some() || (spoken || begins) && random(value);
    fits && (named || known && !to_read)
}

/// `1234567890:AA…`, as BotFather hands it out.
fn telegram(value: &str) -> bool {
    value
        .split_once(":AA")
        .is_some_and(|(bot, _)| bot.len() >= 8 && bot.bytes().all(|b| b.is_ascii_digit()))
}

/// Letters and digits in turns, as no word or name has them.
fn random(value: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':');
    let bytes = value.as_bytes();
    let turns = bytes
        .windows(2)
        .filter(|two| {
            two.iter().all(u8::is_ascii_alphanumeric)
                && two[0].is_ascii_digit() != two[1].is_ascii_digit()
        })
        .count();
    value.len() >= 20 && bytes.iter().all(|b| plain(*b)) && turns >= 5
}

/// The words, each with where it begins.
fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let between = |c: char| c.is_whitespace() || "\"'`,;<>()[]{}|".contains(c);
    let mut at = 0;
    text.split_inclusive(between).map(move |piece| {
        let start = at;
        at += piece.len();
        (start, piece.trim_end_matches(between))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        keys_in(text).into_iter().map(|at| &text[at]).collect()
    }

    /// Made up, all of them.
    #[test]
    fn a_key_is_found_however_it_is_said() {
        for (text, key) in [
            (
                "here is my tavily key tvly-dev-a1b2c3d4e5f6g7h8",
                "tvly-dev-a1b2c3d4e5f6g7h8",
            ),
            ("sk-proj-Ab12Cd34Ef56Gh78", "sk-proj-Ab12Cd34Ef56Gh78"),
            (
                "save \"ghp_Ab12Cd34Ef56Gh78Ij90\", please.",
                "ghp_Ab12Cd34Ef56Gh78Ij90",
            ),
            (
                "My key is 9f3c1a77b20e4d5c8a6b1f0e2d3c4b5a.",
                "9f3c1a77b20e4d5c8a6b1f0e2d3c4b5a",
            ),
            ("BRAVE_API_KEY=BSAx9y8z7w6v5u4t3s2", "BSAx9y8z7w6v5u4t3s2"),
            ("api_key: q1w2e3r4t5y6u7i8o9p0", "q1w2e3r4t5y6u7i8o9p0"),
            (
                "the token: 12345:AAH-9x8y7z6w5v4u3t2s",
                "12345:AAH-9x8y7z6w5v4u3t2s",
            ),
            (
                "my bot token is 123456789:AAH9x8y7z6w5v4u3t2s1",
                "123456789:AAH9x8y7z6w5v4u3t2s1",
            ),
            ("secret=pa/ss+w0rd/with#signs", "pa/ss+w0rd/with#signs"),
            // By how they begin: nobody says "key" here.
            (
                "no, use BSA4x7f2x9c1xq8w3e5r instead",
                "BSA4x7f2x9c1xq8w3e5r",
            ),
            (
                "try fc-9a8b7c6d5e4f3a2b1c0d please",
                "fc-9a8b7c6d5e4f3a2b1c0d",
            ),
            (
                "it is 1234567890:AAH9x8y7z6w5v4u3t2s1",
                "1234567890:AAH9x8y7z6w5v4u3t2s1",
            ),
        ] {
            assert_eq!(found(text), [key], "{text}");
        }
        // Asked for it, they paste it and say no more.
        let pasted = "BSAx9y8z7w6v5u4t3s2r1";
        assert_eq!(found(&format!(" {pasted}\n")), [pasted]);
        let two = "key a1b2c3d4e5f6g7h8i9j0 and token z9y8x7w6v5u4t3s2r1q0";
        assert_eq!(found(two).len(), 2);
        let long = format!("my key é {}", "a1".repeat(30));
        assert_eq!(found(&long), ["a1".repeat(30)]);
    }

    /// What isn't found stays readable: his work is mostly code.
    #[test]
    fn code_and_plain_words_stay() {
        for text in [
            "the dictionary key user_profile_settings_v2_2024 is missing",
            "why does token.refresh_after_seconds_3600 fail?",
            "commit 4b2f9c1d7e8a3f6b5c0d9e8f7a6b5c4d3e2f1a0b broke it",
            "read the token docs at https://a.example/v1/a1b2c3d4e5f6g7h8i9j0",
            "API_KEY=your_key_here",
            "password: swordfish",
            "decode this token eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2ln",
            "set the key in process.env.OPENAI_API_KEY",
            "press the key Ctrl+Alt+Shift+F12",
            "rename re_export_all_names_v2 to sk_learn_pipeline_step_12",
            "the request req_011CSHoEeqs5C35K2UUGTcfe failed at 12:30",
            "youtube.com/watch?v=a1b2c3d4e5f6",
            "report-2026-12-31-final.docx",
            "",
        ] {
            assert!(found(text).is_empty(), "{text}: {:?}", found(text));
        }
    }
}
