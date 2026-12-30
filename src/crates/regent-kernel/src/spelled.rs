//! Text a person is about to say yes to, with nothing left unseen.
//!
//! An approval card is only worth something if it shows what will run. A
//! right-to-left override, a zero-width character or a terminal escape makes
//! `del report.pdf` read as something else, so a card spells them out.

use crate::threat::is_invisible_or_control;

/// `text` with every hidden or control character written as `<U+202E>`. Line
/// breaks, tabs and the joiners inside emoji and joined scripts stay.
#[must_use]
pub fn spell_out(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut shown = String::with_capacity(text.len());
    let mut last = ' ';
    for c in text.chars() {
        let joins = matches!(c, '\u{200C}' | '\u{200D}') && !last.is_ascii();
        // A lone carriage return lets a terminal write over the line.
        if (is_invisible_or_control(c) && !joins) || c == '\r' {
            shown.push_str(&format!("<U+{:04X}>", u32::from(c)));
        } else {
            shown.push(c);
        }
        last = c;
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::spell_out;

    #[test]
    fn what_a_card_would_hide_is_written_out() {
        for (hidden, shown) in [
            ("open \u{202E}fdp.exe", "open <U+202E>fdp.exe"),
            ("rm\u{200B} -rf /", "rm<U+200B> -rf /"),
            ("ls\u{1b}[2K\rrm x", "ls<U+001B>[2K<U+000D>rm x"),
            ("a\u{200D}b", "a<U+200D>b"),
            ("ok\u{E0072}", "ok<U+E0072>"),
        ] {
            assert_eq!(spell_out(hidden), shown);
        }
    }

    #[test]
    fn ordinary_text_is_shown_as_it_is() {
        for text in [
            "line one\nline two\tend",
            "👩‍👩‍👧 ❤️",
            "می‌خواهم",
            "Привет, 世界",
        ] {
            assert_eq!(spell_out(text), text);
        }
        assert_eq!(spell_out("windows\r\nlines"), "windows\nlines");
    }
}
