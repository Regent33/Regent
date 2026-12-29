//! PowerShell single-quoted literals. PowerShell ends one at any of five
//! quote characters, not only `'`: a `’` in typed text or a model-chosen
//! target closed the string and ran whatever followed (reproduced
//! 2026-10-18). Each is doubled, which PowerShell reads back as one.

const QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}'];

/// `text` as a PowerShell single-quoted literal, quotes included.
#[must_use]
pub(crate) fn ps_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('\'');
    for c in text.chars() {
        if QUOTES.contains(&c) {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

#[cfg(test)]
#[path = "tests/ps_quote.rs"]
mod tests;
