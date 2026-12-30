//! What the model is told after an edit, so that it needn't read the file again:
//! where its text now stands with the lines around it, or, when the snippet
//! wasn't there, what is there instead. One coding task read the same file ten
//! times, each time after an edit of its own (owner's run, 2026-12-29).

use super::edit_match::{EditError, norm};

/// Lines of the file shown on each side of a change.
const AROUND: usize = 3;
const LONGEST_LINE: usize = 200;
/// Of the lines that come closest to a snippet that isn't there.
const CLOSEST: usize = 14;

fn numbered(lines: &[&str], from: usize, to: usize) -> Vec<String> {
    let shown = lines.iter().enumerate().take(to).skip(from);
    let line = |(i, line): (usize, &&str)| {
        let text: String = line
            .trim_end_matches('\r')
            .chars()
            .take(LONGEST_LINE)
            .collect();
        format!("{}: {text}", i + 1)
    };
    shown.map(line).collect()
}

/// Where the change from `before` to `after` stands, numbered as `read_file`
/// numbers it: the lines around it, and the new ones by their numbers alone.
#[must_use]
pub fn stands(before: &str, after: &str) -> String {
    let (old, new): (Vec<_>, Vec<_>) = (before.split('\n').collect(), after.split('\n').collect());
    let same = |a: &(&&str, &&str)| a.0 == a.1;
    let top = old.iter().zip(&new).take_while(same).count();
    let rest = old.len().min(new.len()) - top;
    let tail = old.iter().rev().zip(new.iter().rev()).take(rest);
    let end = new.len() - tail.take_while(same).count();
    let mut said = numbered(&new, top.saturating_sub(AROUND), top);
    said.push(match end - top {
        0 => format!("(removed here, before line {})", top + 1),
        1 => format!("{end}: (your text)"),
        _ => format!("{}-{end}: (your text)", top + 1),
    });
    said.extend(numbered(&new, end, end + AROUND));
    said.join("\n")
}

/// Why `old` wasn't replaced, with what helps to get it right the next time.
#[must_use]
pub fn why_not(src: &str, old: &str, new: &str, error: &EditError) -> String {
    match error {
        EditError::Ambiguous { count } => {
            let at: Vec<_> = places(src, old).iter().map(usize::to_string).collect();
            let at = match at.len() {
                0 => String::new(),
                _ => format!(", at lines {}", at.join(", ")),
            };
            format!("is not unique ({count} matches{at}): add lines around it")
        }
        EditError::NotFound => {
            let plain = |text: &str| text.replace("\r\n", "\n");
            let (view, wanted) = (plain(src), plain(new));
            if wanted.trim().len() >= 20 && view.contains(wanted.trim()) {
                let line = view.split(wanted.trim()).next().unwrap_or_default();
                let line = line.matches('\n').count() + 1;
                return format!("not found, but the new text is there already, at line {line}");
            }
            closest(&view, &plain(old)).map_or_else(
                || "not found, and nothing like it either: search for it".to_owned(),
                |lines| format!("not found. What comes closest:\n{lines}"),
            )
        }
    }
}

/// The first line of each place `old` stands at, up to six.
fn places(src: &str, old: &str) -> Vec<usize> {
    let hits = src.match_indices(old).take(6);
    hits.map(|(at, _)| src[..at].matches('\n').count() + 1)
        .collect()
}

/// Every line of the snippet that is in the file votes for where the snippet
/// would begin; half of them have to agree.
fn closest(src: &str, old: &str) -> Option<String> {
    let key = |line: &str| norm(line).split_whitespace().collect::<Vec<_>>().join(" ");
    let tells = |key: &String| key.chars().filter(|c| c.is_alphanumeric()).count() > 1;
    let lines: Vec<&str> = src.split('\n').collect();
    let keys: Vec<String> = lines.iter().map(|line| key(line)).collect();
    let wanted: Vec<String> = old.split('\n').map(key).collect();
    let mut votes = std::collections::HashMap::<isize, usize>::new();
    for (offset, wish) in wanted.iter().enumerate().filter(|(_, key)| tells(key)) {
        for (i, _) in keys.iter().enumerate().filter(|(_, key)| *key == wish) {
            *votes.entry(i as isize - offset as isize).or_default() += 1;
        }
    }
    let told = wanted.iter().filter(|key| tells(key)).count();
    let (start, count) = votes.into_iter().max_by_key(|(at, n)| (*n, -at))?;
    let from = usize::try_from(start).unwrap_or_default();
    let to = from + wanted.len().min(CLOSEST);
    (count * 2 >= told).then(|| numbered(&lines, from, to).join("\n"))
}

#[cfg(test)]
#[path = "tests/edit_report.rs"]
mod tests;
