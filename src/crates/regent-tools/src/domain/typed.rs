//! Whether a text box holds what was typed into it. An app may drop letters
//! that come too fast, close a bracket by itself, or correct a word.

/// Read back at most this much of the box.
const SHOWN: usize = 200;

/// The end of the box as it reads, when that isn't `typed`. `before` is what
/// stands before the caret. `None` as well for an empty box: it was sent.
pub(crate) fn reads_instead(typed: &str, before: &str) -> Option<String> {
    let (typed, there) = (plain(typed), plain(before));
    // Some boxes tell their lines apart by nothing at all.
    let one_line = |text: &str| text.replace('\n', "");
    if there.is_empty() || one_line(&there).ends_with(&one_line(&typed)) {
        return None;
    }
    let shown = typed.chars().count().min(SHOWN) + 10;
    let skip = there.chars().count().saturating_sub(shown);
    Some(there.chars().skip(skip).collect())
}

/// Whether a box that holds `whole` can read `before` ahead of its caret. Not
/// where it holds nothing: there is no telling then.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn within(before: &str, whole: &str) -> bool {
    let bare = |text: &str| -> String {
        let text = plain(text);
        text.chars().filter(|c| !c.is_whitespace()).collect()
    };
    let whole = bare(whole);
    whole.is_empty() || whole.contains(&bare(before))
}

/// How many characters at the end of `chosen` typing `typed` must not replace.
/// A double click takes the space behind a word along, in some boxes the full
/// stop too: "Friday" changed to "Saturday" ran into the next sentence.
pub(crate) fn spared(chosen: &str, typed: &str) -> usize {
    let is_end = |c: char| !c.is_alphanumeric();
    let word = chosen.trim_end_matches(is_end);
    let one = !word.is_empty() && !word.contains(char::is_whitespace);
    if !one || typed.is_empty() || typed.ends_with(is_end) {
        return 0;
    }
    chosen[word.len()..].chars().count()
}

/// `typed` without the ending that stays `behind` what it replaces: a file's name
/// is selected up to its ".txt", and "final.txt" made "final.txt.txt".
pub(crate) fn without_ending<'a>(typed: &'a str, behind: &str) -> &'a str {
    let ending = behind.trim_end();
    let is_one = ending.len() > 1
        && ending.starts_with('.')
        && ending[1..].chars().all(char::is_alphanumeric);
    let at = typed.len().saturating_sub(ending.len());
    match typed.get(at..) {
        Some(end) if is_one && at > 0 && end.eq_ignore_ascii_case(ending) => &typed[..at],
        _ => typed,
    }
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
    // Browsers write this for a thing in the text that is no letter.
    let text = text.replace('\u{fffc}', "");
    text.trim_end().chars().map(same).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ending_that_stays_is_not_typed_again() {
        assert_eq!(without_ending("final.txt", ".txt"), "final");
        assert_eq!(without_ending("Final.TXT", ".txt"), "Final");
        for (typed, behind) in [
            ("final.pdf", ".txt"),
            ("final", ".txt"),
            (".txt", ".txt"),
            ("Saturday.", ". A quiet"),
            ("final.txt", ""),
        ] {
            assert_eq!(without_ending(typed, behind), typed, "{behind}");
        }
    }

    #[test]
    fn a_word_is_replaced_and_what_stands_behind_it_stays() {
        assert_eq!(spared("Friday. ", "Saturday"), 2);
        assert_eq!(spared("Friday ", "Saturday"), 1);
        assert_eq!(spared("Friday", "Saturday"), 0);
        // Chosen on purpose: more than a word, or its own end is typed.
        assert_eq!(spared("on Friday. ", "Saturday"), 0);
        assert_eq!(spared("Friday. ", "Saturday."), 0);
        assert_eq!(spared("... ", "x"), 0);
    }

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

    /// "Ben", typed into the field To: "New message To Ben" was read, and it was
    /// typed all over again (2026-12-28).
    #[test]
    fn what_stands_above_a_box_is_not_in_it() {
        assert!(!within("New message\nTo\nBen", "Ben"));
        assert!(within("moved to ", "The meeting moved to  Thursday"));
        assert!(within("anything", ""), "it says nothing of itself");
        let list = "Bring the budget\nBring the photos";
        assert_eq!(
            reads_instead(list, "Hi.Bring the budgetBring the photos\u{fffc}"),
            None
        );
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
