//! Text on its way in: keys masked, unseen characters out.

use regent_kernel::{is_invisible_or_control, redact_secrets};

/// `text` as it may be stored.
pub fn clean(text: &str) -> String {
    let seen: String = text
        .chars()
        // The joiners some scripts and emoji need stay (U+200C to U+200F).
        .filter(|c| {
            ('\u{200C}'..='\u{200F}').contains(c) || (*c != '\r' && !is_invisible_or_control(*c))
        })
        .collect();
    redact_secrets(&mask_logins(&mask_private_keys(seen)))
}

/// The first line that says something, at most `max` characters of it.
pub fn one_line(text: &str, max: usize) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty());
    let line = line.unwrap_or_default();
    match line.char_indices().nth(max) {
        Some((cut, _)) => format!("{}…", line[..cut].trim_end()),
        None => line.to_owned(),
    }
}

/// A private key pasted into a chat: everything between its two marks.
fn mask_private_keys(text: String) -> String {
    const MARK: &str = "PRIVATE KEY-----";
    if !text.contains(MARK) {
        return text;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find(MARK) {
        let body = at + MARK.len();
        out.push_str(&rest[..body]);
        out.push_str("***");
        // Without an end the key may go on to the last letter.
        rest = rest[body..].find("-----END").map_or("", |end| {
            let after = &rest[body + end..];
            let stop = after.find(MARK).map_or(after.len(), |m| m + MARK.len());
            out.push_str(&after[..stop]);
            &after[stop..]
        });
    }
    out.push_str(rest);
    out
}

/// `postgres://ana:hunter2@db`: the password in an address.
fn mask_logins(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let start = at + 3;
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let host = rest
            .find(|c: char| c.is_whitespace() || "/?#\"'<>`)".contains(c))
            .unwrap_or(rest.len());
        let login = rest[..host].rfind('@').map(|end| &rest[..end]);
        if let Some((user, word)) = login.and_then(|l| l.split_once(':')) {
            out.push_str(user);
            out.push_str(":***");
            rest = &rest[user.len() + 1 + word.len()..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{clean, one_line};

    #[test]
    fn keys_and_passwords_do_not_come_along() {
        let key = format!("sk-ant-{}", "a1b2c3d4e5f6");
        let text = clean(&format!("use {key} for it, DB_PASSWORD=hunter22 too"));
        assert!(
            !text.contains("a1b2c3") && !text.contains("hunter22"),
            "{text}"
        );
        let text = clean("connect to postgres://ana:hunter2@db.example/shop?x=1 now");
        assert_eq!(
            text,
            "connect to postgres://ana:***@db.example/shop?x=1 now"
        );
        let plain = "see https://a.example/b@c:d";
        assert_eq!(clean(plain), plain);
    }

    #[test]
    fn a_private_key_is_masked_whole_even_when_it_was_cut_off() {
        let block = |end: &str| format!("a\n-----BEGIN RSA PRIVATE KEY-----\nMIIE\nabc{end}");
        let text = clean(&block("\n-----END RSA PRIVATE KEY-----\nafter"));
        assert!(!text.contains("MIIE") && !text.contains("abc"), "{text}");
        assert!(text.ends_with("after"), "{text}");
        assert!(!clean(&block("")).contains("MIIE"));
    }

    #[test]
    fn text_a_reader_cannot_see_is_dropped() {
        let hidden = "a\u{202E}b\u{E0041}c\r\nd\u{1b}[0m\te";
        assert_eq!(clean(hidden), "abc\nd[0m\te");
        assert_eq!(clean("👩\u{200D}💻"), "👩\u{200D}💻");
    }

    #[test]
    fn a_title_is_one_short_line() {
        assert_eq!(one_line("\n  Fix the page  \nmore", 80), "Fix the page");
        assert_eq!(one_line("ééééé", 3), "ééé…");
    }
}
