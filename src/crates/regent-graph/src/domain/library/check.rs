//! What is wrong with the pages, as far as it can be read off them.

use super::names::{same, visible};
use super::page::{claims, links, unescaped};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Something to look at. Regent only says it; what to do about it is up to
/// the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// `dead_link`, `lost_source`, `unlinked`, `contradiction` or `outdated`.
    pub kind: &'static str,
    /// Titles of pages that are there.
    pub pages: Vec<String>,
    pub text: String,
}

/// What shows without a model: links to pages that aren't there, sources whose
/// file is gone, and pages no other page links to.
///
/// ponytail: only the links Regent wrote count, as on the map, so a `[[Cebu]]`
/// in the owner's own note doesn't. Read those too when people miss them.
pub(crate) fn faults(pages: &[(String, String)], sources: &[String]) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut linked = BTreeSet::new();
    let mut lost: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (title, text) in pages {
        for link in links(text).collect::<BTreeSet<_>>() {
            let mut titles = pages.iter().map(|(title, _)| title);
            match titles.find(|there| same(there, link)) {
                Some(there) if there == title => {}
                Some(there) => {
                    linked.insert(there);
                }
                None => found.push(Finding {
                    kind: "dead_link",
                    pages: vec![title.clone()],
                    text: format!("Links to \"{}\", a page that doesn't exist.", words(link)),
                }),
            }
        }
        for source in claims(title, text).into_iter().filter_map(|c| c.source) {
            if !sources.iter().any(|there| same(there, &source)) {
                let naming = lost.entry(source).or_default();
                if naming.last() != Some(title) {
                    naming.push(title.clone());
                }
            }
        }
    }
    found.extend(lost.into_iter().map(|(source, pages)| Finding {
        kind: "lost_source",
        pages,
        text: format!(
            "The source \"{}\" is gone, so what it says can't be looked up.",
            words(&source)
        ),
    }));
    // Nothing can link to the only page there is.
    let alone = pages
        .iter()
        .map(|(title, _)| title)
        .filter(|title| pages.len() > 1 && !linked.contains(title));
    found.extend(alone.map(|title| Finding {
        kind: "unlinked",
        pages: vec![title.clone()],
        text: "No other page links to it.".to_owned(),
    }));
    found
}

/// Each source in `log.md` with the day it was added, the oldest first.
pub(crate) fn added(log: &str) -> Vec<(&str, &str)> {
    log.lines()
        .filter_map(|line| {
            let (day, rest) = line.strip_prefix("- ")?.split_once(": [[sources/")?;
            Some((rest.split_once('|')?.0, day))
        })
        .collect()
}

/// Text from a page as one line of plain words, to show or to number.
pub(crate) fn words(text: &str) -> String {
    let text = visible(&unescaped(text));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
