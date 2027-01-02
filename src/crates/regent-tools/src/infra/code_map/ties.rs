//! How the parts of a project hang together: which files a file leans on, and
//! which lean on it. By the names they use. A name that several files declare
//! ties nobody to anybody.

use super::files::{Source, number};
use super::map::{folder, is_test, speaks};
use std::cmp::Reverse;
use std::collections::HashMap;

/// So many of each are named.
const MOST: usize = 15;

/// Who declares each name, where only one file of its language does, and the name
/// itself. Only names that speak: `run` and `out` tied Regent's sandbox to the
/// agent above it, which it knows nothing of.
pub(super) fn owners(files: &[Source]) -> HashMap<(usize, u64), (usize, &str)> {
    let mut owners: HashMap<(usize, u64), Option<(usize, &str)>> = HashMap::new();
    for (at, file) in files.iter().enumerate() {
        for d in file.code.declares.iter().filter(|d| speaks(&d.name)) {
            let name = (file.code.language, number(&d.name));
            let owner = owners.entry(name).or_insert(Some((at, &d.name)));
            if owner.is_none_or(|(owner, _)| owner != at) {
                *owner = None;
            }
        }
    }
    let one = |(name, owner): (_, Option<(usize, _)>)| Some((name, owner?));
    owners.into_iter().filter_map(one).collect()
}

/// For the part of the project that `inside` picks: what it leans on, and what
/// leans on it, each with how many names tie them. `as_named` says how another
/// file is called: itself, or its folder.
pub(super) fn of(
    files: &[Source],
    inside: &dyn Fn(&Source) -> bool,
    as_named: &dyn Fn(&Source) -> String,
) -> (Vec<String>, Vec<String>) {
    let owners = owners(files);
    let (mut leans_on, mut used_by) = (HashMap::new(), HashMap::new());
    for (at, file) in files.iter().enumerate() {
        let here = inside(file);
        for word in file.words() {
            let owner = owners.get(&(file.code.language, *word));
            let Some((owner, _)) = owner.copied().filter(|(owner, _)| *owner != at) else {
                continue;
            };
            match (here, inside(&files[owner])) {
                (true, false) => *leans_on.entry(as_named(&files[owner])).or_insert(0usize) += 1,
                (false, true) => *used_by.entry(as_named(file)).or_insert(0usize) += 1,
                _ => {}
            }
        }
    }
    (ranked(leans_on), ranked(used_by))
}

fn ranked(all: HashMap<String, usize>) -> Vec<String> {
    let mut all: Vec<(String, usize)> = all.into_iter().collect();
    all.sort_by(|a, b| {
        (Reverse(a.1), is_test(&a.0), &a.0).cmp(&(Reverse(b.1), is_test(&b.0), &b.0))
    });
    let more = all.len().saturating_sub(MOST);
    let mut named: Vec<String> = all
        .iter()
        .take(MOST)
        .map(|(name, ties)| format!("{name} ·{ties}"))
        .collect();
    if more > 0 {
        named.push(format!("… and {more} more"));
    }
    named
}

/// Another part is named by its folder, as deep as the one that was asked about.
pub(super) fn by_folder(depth: usize) -> impl Fn(&Source) -> String {
    move |source| folder(&source.file, depth)
}
