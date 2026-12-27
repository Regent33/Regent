//! Whether a text box holds what was typed into it. An app may drop letters
//! that come too fast, close a bracket by itself, or correct a word.

/// Read back at most this much of the box.
const SHOWN: usize = 200;

/// The end of the box as it reads, when that isn't `typed`. `before` is what
/// stands before the caret. `None` as well for an empty box: it was sent.
pub(crate) fn reads_instead(typed: &str, before: &str) -> Option<String> {
    let (typed, there) = (plain(typed), plain(before));
    if there.is_empty() || there.ends_with(&typed) {
        return None;
    }
    let shown = typed.chars().count().min(SHOWN) + 10;
    let skip = there.chars().count().saturating_sub(shown);
    Some(there.chars().skip(skip).collect())
}

/// Without what an app may write another way and mean the same.
fn plain(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\u{2026}', "...");
    let same = |c| match c {
        '\r' => '\n',
        '\u{a0}' => ' ',
        '\u{2018}' | '\u{2019}' => '\'',
        '\u{201c}' | '\u{201d}' => '"',
        c => c,
    };
    text.trim_end().chars().map(same).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_arrived_as_typed_says_nothing() {
        for (typed, before) in [
            ("Hello there", "Dear Ana,\r\nHello there"),
            ("I don't \"mind\"\n", "I don\u{2019}t \u{201c}mind\u{201d}"),
            ("one\ntwo", "one\rtwo\r"),
            // Enter sent it, and the box is empty again.
            ("hello\n", ""),
        ] {
            assert_eq!(reads_instead(typed, before), None, "{typed}");
        }
    }

    #[test]
    fn what_did_not_is_shown_as_it_reads() {
        assert_eq!(
            reads_instead("Hello there", "Dear Ana, Helo thre").as_deref(),
            Some("Dear Ana, Helo thre")
        );
        assert_eq!(reads_instead("f(x)", "f(x))").as_deref(), Some("f(x))"));
        let long = "x".repeat(3000);
        assert_eq!(reads_instead(&"y".repeat(900), &long).unwrap().len(), 210);
    }
}
