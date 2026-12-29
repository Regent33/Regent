//! A long answer in parts an app will take. Each app has its longest message;
//! one character over it and the whole answer used to be refused, unseen.

use super::format::flatten_markdown;

/// `text` as `max` allows, in one or more messages: cut between paragraphs,
/// else lines, else words. Counted the way the apps count, in UTF-16 units.
#[must_use]
pub fn split_message(text: &str, max: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim_end();
    while rest.encode_utf16().count() > max {
        let room = fits(rest, max);
        let head = &rest[..room];
        // Not so early that a stray blank line makes a tiny message.
        let cut = ["\n\n", "\n", " "]
            .iter()
            .filter_map(|gap| head.rfind(gap))
            .find(|&at| at >= room / 3)
            .unwrap_or(room);
        parts.push(rest[..cut].trim_end().to_owned());
        rest = rest[cut..].trim_start_matches(['\n', ' ']);
    }
    if !rest.is_empty() || parts.is_empty() {
        parts.push(rest.to_owned());
    }
    parts
}

/// How many bytes of `text` are at most `max` UTF-16 units, one character at least.
fn fits(text: &str, max: usize) -> usize {
    let mut units = 0;
    for (at, c) in text.char_indices() {
        units += c.len_utf16();
        if units > max {
            return at.max(text.chars().next().map_or(0, char::len_utf8));
        }
    }
    text.len()
}

/// An answer the way an app shows it: its markdown kept or made plain, and in
/// as many messages as it takes.
#[must_use]
pub fn for_app(text: &str, markdown: bool, max: usize) -> Vec<String> {
    if markdown {
        return split_message(text, max);
    }
    split_message(&flatten_markdown(text), max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_answer_is_one_message() {
        assert_eq!(split_message("hello", 10), ["hello"]);
        assert_eq!(split_message("", 10), [""]);
    }

    #[test]
    fn a_long_one_is_cut_where_a_reader_would_pause() {
        let text = "First part here.\n\nSecond part\nwith a line.";
        assert_eq!(
            split_message(text, 24),
            ["First part here.", "Second part\nwith a line."]
        );
        assert_eq!(
            split_message("one two three four", 9),
            ["one two", "three", "four"]
        );
        assert_eq!(split_message("aaaaaaaaaa", 4), ["aaaa", "aaaa", "aa"]);
    }

    #[test]
    fn nothing_is_lost_and_nothing_is_too_long_in_any_script() {
        for text in [
            "word ".repeat(3000),
            "漢字".repeat(5000),
            "👨‍💻 ok ".repeat(900),
        ] {
            let parts = split_message(&text, 680);
            assert!(parts.iter().all(|p| p.encode_utf16().count() <= 680));
            let squeeze = |t: &str| t.split_whitespace().collect::<String>();
            assert_eq!(squeeze(&parts.concat()), squeeze(&text));
        }
    }

    #[test]
    fn plain_apps_get_no_stars_and_markdown_apps_keep_them() {
        assert_eq!(for_app("**hi**", false, 100), ["hi"]);
        assert_eq!(for_app("**hi**", true, 100), ["**hi**"]);
    }
}
