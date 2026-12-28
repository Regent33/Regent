//! Whether they asked for a signature: then a name is written by hand, and no
//! model draws one that can be read (`strokes::written`).

/// The beginnings of the word in the languages Regent speaks.
const SIGN: [&str; 14] = [
    "signature",
    "signa",
    "firma",
    "pirma",
    "lagda",
    "unterschr",
    "unterzeichn",
    "signier",
    "подпис",
    "签名",
    "签字",
    "簽名",
    "署名",
    "サイン",
];
/// "Sign in" and its like are about a door, not a pen.
const NO_PEN: [&str; 6] = ["in", "up", "out", "on", "off", "into"];

#[must_use]
pub(crate) fn asks_to_sign(words: &str) -> bool {
    let words = words.to_lowercase();
    if SIGN.iter().any(|stem| words.contains(stem)) {
        return true;
    }
    let all: Vec<&str> = words
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    all.iter().enumerate().any(|(i, word)| {
        let next = all.get(i + 1).copied().unwrap_or_default();
        ["sign", "signer", "signe", "signez"].contains(word) && !NO_PEN.contains(&next)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pen_is_told_from_a_door() {
        for yes in [
            "Scroll down and sign for it with a curly signature that says Ana",
            "please sign it",
            "Unterschreib das bitte mit Ana",
            "firma aquí",
            "在这里签名",
        ] {
            assert!(asks_to_sign(yes), "{yes}");
        }
        for no in [
            "sign in to my mail",
            "Sign up and draw a line",
            "draw a cat",
            "",
        ] {
            assert!(!asks_to_sign(no), "{no}");
        }
    }
}
