//! Text with bold words, lists and links, as a mail or a document takes it: from
//! the Markdown a model writes. Done with keys, a bold word and a list took a
//! mail nine steps and came out wrong (2026-12-28).

/// The same text twice: for a box that takes formatting, and for one that doesn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rich {
    pub html: String,
    pub plain: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    Bullet,
    Number,
    Heading(usize),
    Words,
}

#[must_use]
pub fn rich(markdown: &str) -> Rich {
    let (mut html, mut plain) = (String::new(), Vec::new());
    let mut open: Option<&str> = None;
    // Lines that follow each other are one paragraph, as in a letter.
    let mut words: Vec<String> = Vec::new();
    for line in markdown.lines().chain([""]) {
        let (kind, text) = kind(line.trim());
        let list = match kind {
            Line::Bullet => Some("ul"),
            Line::Number => Some("ol"),
            _ => None,
        };
        if !words.is_empty() && (text.is_empty() || kind != Line::Words) {
            html.push_str(&format!("<p>{}</p>", words.join("<br>")));
            words.clear();
        }
        if open != list {
            html.extend(open.map(|tag| format!("</{tag}>")));
            html.extend(list.map(|tag| format!("<{tag}>")));
            open = list;
        }
        let (marked, bare) = inline(text);
        match kind {
            Line::Bullet | Line::Number => html.push_str(&format!("<li>{marked}</li>")),
            Line::Heading(n) => html.push_str(&format!("<h{n}>{marked}</h{n}>")),
            Line::Words if !text.is_empty() => words.push(marked),
            Line::Words => {}
        }
        let head = line.trim().len() - text.len();
        plain.push(match kind {
            Line::Bullet => format!("- {bare}"),
            Line::Number => format!("{}{bare}", &line.trim()[..head]),
            _ => bare,
        });
    }
    let plain = plain.join("\n").trim_end().to_owned();
    Rich { html, plain }
}

/// The last words of `plain`, as they stand before the caret once all is there:
/// an app draws the mark of a list its own way.
#[must_use]
pub fn ending(plain: &str) -> &str {
    let last = plain.lines().rev().find(|line| !line.trim().is_empty());
    kind(last.unwrap_or_default().trim()).1
}

fn kind(line: &str) -> (Line, &str) {
    let marks = line.len() - line.trim_start_matches('#').len();
    if (1..=6).contains(&marks) && line[marks..].starts_with(' ') {
        return (Line::Heading(marks), line[marks..].trim());
    }
    for mark in ["- ", "* ", "• "] {
        if let Some(text) = line.strip_prefix(mark) {
            return (Line::Bullet, text.trim());
        }
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    match line[digits..].strip_prefix(". ") {
        Some(text) if (1..=3).contains(&digits) => (Line::Number, text.trim()),
        _ => (Line::Words, line),
    }
}

/// Bold, italic, code and links within a line; a mark without its other half
/// is itself.
fn inline(text: &str) -> (String, String) {
    const MARKS: [(&str, &str); 4] = [("**", "b"), ("__", "b"), ("*", "i"), ("`", "code")];
    let (mut html, mut plain, mut rest) = (String::new(), String::new(), text);
    'text: while let Some(c) = rest.chars().next() {
        for (mark, tag) in MARKS {
            let inner = rest.strip_prefix(mark).and_then(|r| r.split_once(mark));
            if let Some((inner, after)) = inner
                && !inner.is_empty()
                && inner.trim() == inner
            {
                let (marked, bare) = inline(inner);
                html.push_str(&format!("<{tag}>{marked}</{tag}>"));
                plain.push_str(&bare);
                rest = after;
                continue 'text;
            }
        }
        if let Some((name, after)) = rest.strip_prefix('[').and_then(|r| r.split_once("]("))
            && let Some((to, after)) = after.split_once(')')
            && ["https://", "http://", "mailto:"]
                .iter()
                .any(|s| to.starts_with(s))
        {
            html.push_str(&format!("<a href=\"{}\">{}</a>", safe(to), safe(name)));
            plain.push_str(&format!("{name} ({to})"));
            rest = after;
            continue;
        }
        html.push_str(&safe(c.encode_utf8(&mut [0; 4])));
        plain.push(c);
        rest = &rest[c.len_utf8()..];
    }
    (html, plain)
}

fn safe(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    text.replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
#[path = "tests/rich.rs"]
mod tests;
