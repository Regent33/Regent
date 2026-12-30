//! A page's text as a visitor sees it. What a page hides from people (comments,
//! templates, `display:none`, text of size zero) is a favourite place to talk
//! to an AI, so none of it reaches the model.
//!
//! ponytail: one pass over the tags, not a browser. It reads `hidden` and
//! inline styles; text hidden by a stylesheet, by `opacity:0` (which ordinary
//! pages use for fade-ins) or by its color still comes through, marked as
//! outside text like the rest. Rendering the page would settle those.

use regex::{Captures, Regex};
use std::sync::LazyLock;

/// Tags whose content is never page text.
const UNSEEN: &[&str] = &["script", "style", "noscript", "template"];
/// Tags that hold nothing, so they can't open a hidden part.
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

pub(in crate::infra) fn html_to_text(html: &str) -> String {
    let mut text = String::with_capacity(html.len() / 4);
    let mut rest = html;
    // The hidden element we are inside, and how many of the same name are open.
    let mut hidden: Option<(String, usize)> = None;
    while let Some(start) = rest.find('<') {
        let (before, from_tag) = rest.split_at(start);
        if hidden.is_none() {
            text.push_str(before);
        }
        if let Some(comment) = from_tag.strip_prefix("<!--") {
            // Only `-->` ends a comment, or the end of the page.
            rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
            continue;
        }
        let Some(tag) = tag_at(from_tag) else {
            // A lone `<`, as in "a < b".
            if hidden.is_none() {
                text.push('<');
            }
            rest = &from_tag[1..];
            continue;
        };
        rest = &from_tag[tag.len..];
        text.push(' ');
        // A new `<p>` ends the one before it.
        if tag.name == "p" && matches!(&hidden, Some((name, _)) if name == "p") {
            hidden = None;
            if tag.closes {
                continue;
            }
        }
        match &mut hidden {
            Some((name, open)) if *name == tag.name => {
                *open = if tag.closes { *open - 1 } else { *open + 1 };
                if *open == 0 {
                    hidden = None;
                }
            }
            Some(_) => {}
            None if !tag.closes && is_hidden(&tag) => hidden = Some((tag.name.clone(), 1)),
            None => {}
        }
        // Raw text: nothing inside is a tag, whatever it looks like.
        if !tag.closes {
            let end = match tag.name.as_str() {
                "script" => &*SCRIPT_END,
                "style" => &*STYLE_END,
                _ => continue,
            };
            rest = end.find(rest).map_or("", |end| &rest[end.start()..]);
        }
    }
    if hidden.is_none() {
        text.push_str(rest);
    }
    let decoded = ENTITY.replace_all(&text, character);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

static SCRIPT_END: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)</script"));
static STYLE_END: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)</style"));
static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"^<(/?)([a-zA-Z][^\s/>]*|[!?])"));
static ATTRIBUTE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"([^\s=/"'>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?"#));
static ENTITY: LazyLock<Regex> =
    LazyLock::new(|| re(r"&(?:#([xX]?)([0-9a-fA-F]{1,7})|(amp|lt|gt|quot|apos|nbsp));"));
static UNSEEN_STYLE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?ix)
        display \s*:\s* none
        | visibility \s*:\s* (?:hidden | collapse)
        | font-size \s*:\s* 0 (?:\.0+)? (?:px|em|rem|pt|%)? \s* (?:;|!|$)
        | (?:left | top | text-indent) \s*:\s* -\d{4,}
        | clip \s*:\s* rect\( \s* 0")
});

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a fixed pattern")
}

struct Tag<'a> {
    name: String,
    attributes: &'a str,
    closes: bool,
    len: usize,
}

/// The tag at the start of `text` (which starts with `<`).
fn tag_at(text: &str) -> Option<Tag<'_>> {
    let found = TAG.captures(text)?;
    let head = found.get(0)?.end();
    let mut end = text.len();
    // A `>` inside a quoted value is part of the value; a quote opens one only
    // after `=`, as in a browser.
    let (mut quote, mut last) = (None, ' ');
    for (at, c) in text[head..].char_indices() {
        match quote {
            Some(open) if open == c => quote = None,
            Some(_) => {}
            None if c == '>' => {
                end = head + at;
                break;
            }
            None if last == '=' && matches!(c, '"' | '\'') => quote = Some(c),
            None => {}
        }
        if !c.is_whitespace() {
            last = c;
        }
    }
    Some(Tag {
        name: found[2].to_ascii_lowercase(),
        attributes: &text[head..end],
        closes: !found[1].is_empty(),
        len: (end + 1).min(text.len()),
    })
}

fn is_hidden(tag: &Tag<'_>) -> bool {
    let name = tag.name.as_str();
    // Hiding the whole page is how some sites wait for their fonts.
    if VOID.contains(&name) || matches!(name, "html" | "body" | "!" | "?") {
        return false;
    }
    UNSEEN.contains(&name)
        || ATTRIBUTE.captures_iter(tag.attributes).any(|found| {
            let value = (2..=4)
                .find_map(|i| found.get(i))
                .map_or("", |v| v.as_str());
            match found[1].to_ascii_lowercase().as_str() {
                "hidden" => true,
                "style" => UNSEEN_STYLE.is_match(value),
                _ => false,
            }
        })
}

/// `&amp;`, `&#8217;`, `&#x69;` as the character a visitor sees.
fn character(found: &Captures<'_>) -> String {
    let Some(digits) = found.get(2) else {
        return match &found[3] {
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            "nbsp" => " ",
            _ => "&",
        }
        .to_owned();
    };
    let base = if found[1].is_empty() { 10 } else { 16 };
    u32::from_str_radix(digits.as_str(), base)
        .ok()
        .and_then(char::from_u32)
        .map_or_else(|| found[0].to_owned(), String::from)
}

#[cfg(test)]
#[path = "tests/page_text.rs"]
mod tests;
