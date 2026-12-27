//! A page: plain Markdown, one claim a line, each ending in its source. The
//! links are paths from the Library folder, which is how Obsidian reads them.

use super::names::visible;

const SOURCE: &str = " ([[sources/";
const SEE_ALSO: &str = "See also [[";
/// What Markdown or Obsidian would act on, so [`plain`] puts a `\` before it.
const ACTIVE: [char; 6] = ['\\', '[', ']', '<', '>', '`'];

/// One line of a page. `source` is `None` for what a person wrote there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub page: String,
    pub claim: String,
    pub source: Option<String>,
}

pub(crate) fn page_link(title: &str) -> String {
    format!("[[pages/{title}|{title}]]")
}

pub(crate) fn source_link(name: &str) -> String {
    format!("[[sources/{name}|{name}]]")
}

/// `text` as one line of words. What Markdown or Obsidian would load, run or
/// hide (a picture's address, HTML, inline code, `%%comments%%`) and a link
/// that could sign for another source stay visible as plain characters.
pub(crate) fn plain(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut plain = String::with_capacity(line.len());
    for c in visible(&line).replace("%%", "").chars() {
        if ACTIVE.contains(&c) {
            plain.push('\\');
        }
        plain.push(c);
    }
    plain
}

/// The words [`plain`] was given, for a reader that shows no Markdown.
pub(crate) fn unescaped(claim: &str) -> String {
    let mut words = String::with_capacity(claim.len());
    let mut chars = claim.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.next_if(|next| c == '\\' && ACTIVE.contains(next)) {
            Some(escaped) => words.push(escaped),
            None => words.push(c),
        }
    }
    words
}

/// `page` with what `source` says on it. Every other line stays: other
/// sources' claims, and what a person wrote.
pub(crate) fn merge(
    page: Option<&str>,
    title: &str,
    source: &str,
    claims: &[String],
    links: &[&str],
) -> String {
    let mark = format!(" ({})", source_link(source));
    let heading = format!("# {title}\n");
    let mut lines: Vec<String> = page
        .unwrap_or(&heading)
        .lines()
        // Left by an earlier try that never finished.
        .filter(|line| !line.ends_with(&mark))
        .map(str::to_owned)
        .collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    if lines.last().is_some_and(|line| !line.starts_with("- ")) {
        lines.push(String::new());
    }
    lines.extend(claims.iter().map(|c| format!("- {}{mark}", plain(c))));
    if !links.is_empty() {
        let links: Vec<_> = links.iter().map(|title| page_link(title)).collect();
        lines.push(format!("- See also {}{mark}", links.join(", ")));
    }
    lines.join("\n") + "\n"
}

/// What `page` says, line by line, without its headings and "See also"s.
pub(crate) fn claims(title: &str, page: &str) -> Vec<Claim> {
    items(page)
        .filter(|line| !line.starts_with(SEE_ALSO))
        .map(|line| {
            let signed = line
                .rsplit_once(SOURCE)
                .and_then(|(claim, rest)| Some((claim, rest.split_once('|')?.0)));
            Claim {
                page: title.to_owned(),
                claim: signed.map_or(line, |(claim, _)| claim).to_owned(),
                source: signed.map(|(_, source)| source.to_owned()),
            }
        })
        .collect()
}

/// The titles in `page`'s "See also" lines.
pub(crate) fn links(page: &str) -> impl Iterator<Item = &str> {
    items(page)
        .filter(|line| line.starts_with(SEE_ALSO))
        .flat_map(|line| line.split("[[pages/").skip(1))
        .filter_map(|link| link.split(['|', ']']).next())
}

/// `page`'s lines without their dashes, its headings left out.
fn items(page: &str) -> impl Iterator<Item = &str> {
    page.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.strip_prefix("- ").unwrap_or(line))
}
