//! The anchored replace behind `file_edit` and `apply_patch`: swap the ONE
//! place `old` appears in `src` for `new`, or say why not. Pure, so both
//! tools share one definition of "where does this snippet live".
//!
//! Three tries, strictest first, each requiring a unique hit (an ambiguous
//! exact hit is never retried looser):
//! 1. exact;
//! 2. the snippet's LF line endings as the file's CRLF (a Windows checkout);
//! 3. whole lines, ignoring trailing whitespace and typographic quotes and
//!    dashes, with leading indentation either equal or short by one common
//!    prefix, which the replacement gets back. Ragged indentation drift is
//!    no match: guessing would write wrongly indented code.
//!
//! Whatever matched, text written into a CRLF file is CRLF.

#[derive(Debug, PartialEq, Eq)]
pub enum EditError {
    NotFound,
    Ambiguous { count: usize },
}

/// How the snippet was found, for the tool result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Matched {
    Exact,
    LineEndings,
    Loose,
}

/// Replace the unique occurrence of `old` in `src` with `new`. Callers reject
/// an empty `old` first.
pub fn replace_unique(src: &str, old: &str, new: &str) -> Result<(String, Matched), EditError> {
    let crlf = is_crlf(src);
    let new = if crlf { to_crlf(new) } else { new.to_owned() };
    if let Some(hit) = unique_exact(src, old, &new, Matched::Exact)? {
        return Ok(hit);
    }
    if crlf
        && old.contains('\n')
        && !old.contains('\r')
        && let Some(hit) = unique_exact(src, &to_crlf(old), &new, Matched::LineEndings)?
    {
        return Ok(hit);
    }
    loose(src, old, &new)
}

/// Replaces every place `old` stands at, as for a new name; `None`: nowhere.
pub fn replace_every(src: &str, old: &str, new: &str) -> Option<(String, usize)> {
    let crlf = is_crlf(src);
    let written = |text: &str| if crlf { to_crlf(text) } else { text.to_owned() };
    let old = written(old);
    let count = src.matches(&old).count();
    (count > 0).then(|| (src.replace(&old, &written(new)), count))
}

fn unique_exact(
    src: &str,
    old: &str,
    new: &str,
    how: Matched,
) -> Result<Option<(String, Matched)>, EditError> {
    match src.matches(old).count() {
        0 => Ok(None),
        1 => Ok(Some((src.replacen(old, new, 1), how))),
        count => Err(EditError::Ambiguous { count }),
    }
}

/// Mostly CRLF: a mixed file keeps whatever most of its lines use.
fn is_crlf(src: &str) -> bool {
    let crlf = src.matches("\r\n").count();
    crlf > 0 && crlf * 2 >= src.matches('\n').count()
}

fn to_crlf(s: &str) -> String {
    if s.contains('\r') {
        s.to_owned()
    } else {
        s.replace('\n', "\r\n")
    }
}

fn loose(src: &str, old: &str, new: &str) -> Result<(String, Matched), EditError> {
    let keeps_newline = old.ends_with('\n');
    let body = old.strip_suffix('\n').unwrap_or(old);
    let want: Vec<&str> = body.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    if want.iter().all(|l| l.trim().is_empty()) {
        return Err(EditError::NotFound);
    }
    let want_norm: Vec<String> = want.iter().map(|l| norm(l)).collect();
    let lines = line_spans(src);
    let lines_norm: Vec<String> = lines.iter().map(|(_, l)| norm(l)).collect();
    let n = want.len();
    let hits: Vec<(usize, &str)> = (0..(lines.len() + 1).saturating_sub(n))
        .filter(|&i| lines_norm[i..i + n] == want_norm[..])
        .filter_map(|i| common_indent(&lines[i..i + n], &want).map(|p| (i, p)))
        .collect();
    let (i, prefix) = match hits.as_slice() {
        [] => return Err(EditError::NotFound),
        [one] => *one,
        many => return Err(EditError::Ambiguous { count: many.len() }),
    };
    let start = lines[i].0;
    let (last_start, last) = lines[i + n - 1];
    let mut end = last_start + last.len();
    if keeps_newline {
        let rest = &src[end..];
        end += if rest.starts_with("\r\n") {
            2
        } else {
            usize::from(rest.starts_with('\n'))
        };
    }
    let replacement = indent(new, prefix);
    Ok((
        format!("{}{replacement}{}", &src[..start], &src[end..]),
        Matched::Loose,
    ))
}

/// Each line's byte offset and text, without its terminator.
fn line_spans(src: &str) -> Vec<(usize, &str)> {
    let mut start = 0;
    src.split_inclusive('\n')
        .map(|piece| {
            let at = start;
            start += piece.len();
            (at, piece.trim_end_matches('\n').trim_end_matches('\r'))
        })
        .collect()
}

/// The prefix the file's lines carry over the snippet's, if it is one and the
/// same for every non-blank line; `None` when the drift is ragged.
fn common_indent<'a>(lines: &[(usize, &'a str)], want: &[&str]) -> Option<&'a str> {
    let mut prefix: Option<&str> = None;
    for ((_, have), want) in lines.iter().zip(want) {
        if want.trim().is_empty() {
            continue;
        }
        let (have_lead, want_lead) = (lead(have), lead(want));
        let p = have_lead.strip_suffix(want_lead)?;
        if prefix.is_some_and(|q| q != p) {
            return None;
        }
        prefix = Some(p);
    }
    prefix
}

fn lead(s: &str) -> &str {
    &s[..s.len() - s.trim_start().len()]
}

fn indent(text: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return text.to_owned();
    }
    text.split_inclusive('\n')
        .map(|l| {
            if l.trim().is_empty() {
                l.to_owned()
            } else {
                format!("{prefix}{l}")
            }
        })
        .collect()
}

/// A line as compared loosely: trimmed, with typographic punctuation as ASCII.
pub(super) fn norm(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for c in line.trim().chars() {
        match c {
            '\u{201c}' | '\u{201d}' => out.push('"'),
            '\u{2018}' | '\u{2019}' => out.push('\''),
            '\u{2014}' => out.push_str("--"),
            '\u{2013}' | '\u{2212}' => out.push('-'),
            '\u{2026}' => out.push_str("..."),
            '\u{a0}' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[path = "tests/edit_match.rs"]
mod tests;
