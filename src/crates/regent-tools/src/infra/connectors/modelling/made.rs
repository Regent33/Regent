//! The names a piece of Blender code makes itself. Split from `names.rs`
//! (file-size rule).

use super::Part;
use super::names::{attribute, gives, name, sign};
use std::collections::HashSet;

/// The names this code makes itself: what it sets, defines, imports, loops over.
pub(super) fn made_here(parts: &[Part]) -> HashSet<String> {
    let mut made = HashSet::new();
    for line in parts.split(|part| *part == Part::Line) {
        let first = name(line, Some(0)).unwrap_or_default();
        let mut depth = 0usize;
        // From here on names may be getting a value; with `for`, up to its `in`.
        let (mut from, mut looping) = (0, None);
        for i in 0..line.len() {
            let before = i.checked_sub(1);
            match &line[i] {
                Part::Sign('(' | '[' | '{') => depth += 1,
                Part::Sign(')' | ']' | '}') => depth = depth.saturating_sub(1),
                Part::Sign(':') if depth == 0 && !gives(line, i + 1) => {
                    // `total: float = 0`
                    if i == from + 1 {
                        made.extend(name(line, before).map(str::to_owned));
                    }
                    from = i + 1;
                }
                Part::Sign('=') if gives(line, i) => {
                    if sign(line, before) == Some(':') {
                        made.extend(name(line, i.checked_sub(2)).map(str::to_owned));
                    } else if depth == 0 {
                        made.extend(targets(&line[from..i]));
                    }
                }
                Part::Name(word) if !attribute(line, i) => {
                    let after = name(line, before).unwrap_or_default();
                    let listed = matches!(sign(line, before), Some(',' | '*' | '('));
                    if word == "for" {
                        looping = Some(depth);
                    } else if word == "in" && looping == Some(depth) {
                        looping = None;
                    } else if looping.is_some()
                        || matches!(
                            after,
                            "def" | "class" | "as" | "lambda" | "global" | "nonlocal"
                        )
                        || (listed
                            && matches!(first, "def" | "import" | "from" | "global" | "nonlocal"))
                        || (first == "from" && after == "import")
                    {
                        made.insert(word.clone());
                    }
                }
                _ => {}
            }
        }
        made.extend(of_lambdas(line));
        made.extend(of_methods(line));
    }
    made
}

/// `a, (b, *c)` before a `=`: names that stand for themselves.
fn targets(part: &[Part]) -> impl Iterator<Item = String> + '_ {
    let alone = |i: &usize| !matches!(sign(part, Some(i + 1)), Some('.' | '[' | '('));
    (0..part.len())
        .filter(move |i| !attribute(part, *i) && alone(i))
        .filter_map(|i| name(part, Some(i)).map(str::to_owned))
}

/// `lambda a, b=2: …` anywhere in a line.
fn of_lambdas(line: &[Part]) -> Vec<String> {
    let starts = (0..line.len()).filter(|i| name(line, Some(*i)) == Some("lambda"));
    let own = |start: usize| {
        let end = (start..line.len()).find(|i| line[*i] == Part::Sign(':'));
        let own = start + 1..end.unwrap_or(line.len());
        own.filter(|i| {
            matches!(line[i - 1], Part::Sign(',' | '*'))
                || name(line, Some(i - 1)) == Some("lambda")
        })
        .filter_map(|i| name(line, Some(i)).map(str::to_owned))
        .collect::<Vec<_>>()
    };
    starts.flat_map(own).collect()
}

/// The parameters of a `def` that doesn't begin its line: `class A: def f(x): …`.
fn of_methods(line: &[Part]) -> Vec<String> {
    let Some(start) = line
        .iter()
        .position(|part| *part == Part::Name("def".to_owned()))
    else {
        return Vec::new();
    };
    let mut depth = 0usize;
    let mut own = Vec::new();
    for i in start..line.len() {
        match &line[i] {
            Part::Sign('(' | '[' | '{') => depth += 1,
            Part::Sign(')' | ']' | '}') if depth <= 1 => break,
            Part::Sign(')' | ']' | '}') => depth -= 1,
            Part::Name(word)
                if depth == 1 && matches!(line[i - 1], Part::Sign('(' | ',' | '*')) =>
            {
                own.push(word.clone());
            }
            _ => {}
        }
    }
    own
}
