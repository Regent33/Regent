//! The map of a folder: what the rest of the code leans on. A name that is
//! declared in many places says little about any of them: counted as it stands,
//! `new` and `read` led the map of Regent himself (2027-01-02).

use super::files::{Source, number};
use crate::domain::declarations::Declaration;
use serde_json::json;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

/// Letters of a whole map.
pub(super) const MOST: usize = 9_000;
/// So many of one file's declarations.
const PER_FILE: usize = 8;
/// More files than this, and the folders come first.
const FEW: usize = 150;
/// So many folders, each with so many names.
const FOLDERS: usize = 45;
const PER_FOLDER: usize = 6;

/// Of more than one word, or a type's: `open_shop`, `openShop`, `Shop`. A plain
/// lower-case word is a variable somewhere too.
pub(super) fn speaks(name: &str) -> bool {
    name.len() > 3 && name.chars().any(|c| c == '_' || c.is_uppercase())
}

/// Tests use everything and nothing leans on them.
pub(super) fn is_test(file: &str) -> bool {
    let file = file.to_lowercase();
    let mut parts = file.rsplit('/');
    let name = parts.next().unwrap_or_default();
    let folder = |part: &str| matches!(part, "test" | "tests" | "__tests__" | "spec" | "testdata");
    name.contains("test") || name.contains("spec.") || parts.any(folder)
}

/// In how many other files of the same language each name stands, shared among
/// those who declare it.
struct Weights(HashMap<(usize, u64), usize>);

impl Weights {
    fn of(files: &[&Source]) -> Self {
        let mut declared: HashMap<(usize, u64), usize> = HashMap::new();
        for file in files {
            for d in &file.code.declares {
                let name = (file.code.language, number(&d.name));
                *declared.entry(name).or_default() += 1;
            }
        }
        let mut users: HashMap<(usize, u64), usize> = HashMap::new();
        for file in files {
            for word in file.words() {
                let name = (file.code.language, *word);
                if declared.contains_key(&name) {
                    *users.entry(name).or_default() += 1;
                }
            }
        }
        // One of them is the file it stands in.
        let share = |(name, users)| (name, (users - 1) / declared[&name]);
        Self(users.into_iter().map(share).collect())
    }

    fn of_one(&self, file: &Source, d: &Declaration) -> usize {
        let name = (file.code.language, number(&d.name));
        self.0.get(&name).copied().unwrap_or(0)
    }

    /// The `most` used declarations of a file, and how much they weigh.
    fn best<'b>(&self, file: &'b Source, most: usize) -> (usize, Vec<&'b Declaration>) {
        let mut best: Vec<&Declaration> = file.code.declares.iter().collect();
        best.sort_by_key(|d| (Reverse(self.of_one(file, d)), d.line));
        best.truncate(most);
        (best.iter().map(|d| self.of_one(file, d)).sum(), best)
    }
}

pub(super) fn drawn(files: &[Source]) -> String {
    let all: Vec<&Source> = files.iter().filter(|file| !is_test(&file.file)).collect();
    // Asked about the tests themselves, they are what there is.
    let all = if all.is_empty() {
        files.iter().collect()
    } else {
        all
    };
    let weights = Weights::of(&all);
    let (about, text) = match all.len() > FEW {
        true => (
            json!({ "code_files": files.len(), "next": "path: one of these folders" }),
            by_folder(&all, &weights),
        ),
        false => by_file(files.len(), &all, &weights),
    };
    format!("{about}\n{text}")
}

/// The first `depth` folders of a file's path.
pub(super) fn folder(file: &str, depth: usize) -> String {
    let parts: Vec<&str> = file.split('/').collect();
    let end = parts.len().saturating_sub(1).min(depth);
    if end == 0 {
        ".".to_owned()
    } else {
        parts[..end].join("/")
    }
}

/// As deep as the folders still fit on a page, each with what others use most.
fn by_folder(files: &[&Source], weights: &Weights) -> String {
    let at = |depth: usize| {
        let mut groups: BTreeMap<String, Vec<&Source>> = BTreeMap::new();
        for file in files {
            groups
                .entry(folder(&file.file, depth))
                .or_default()
                .push(file);
        }
        groups
    };
    let deepest = (2..8)
        .map(at)
        .take_while(|groups| groups.len() <= FOLDERS)
        .last();
    let mut text = String::new();
    for (folder, files) in deepest.unwrap_or_else(|| at(1)) {
        let mut names: Vec<(usize, &str)> = (files.iter())
            .flat_map(|file| file.code.declares.iter().map(move |d| (file, d)))
            .map(|(file, d)| (weights.of_one(file, d), d.name.as_str()))
            .filter(|(used, name)| *used > 0 && speaks(name))
            .collect();
        names.sort_by_key(|(used, name)| (Reverse(*used), *name));
        names.dedup();
        let names = names
            .iter()
            .take(PER_FOLDER)
            .map(|(used, name)| format!("{name} ·{used}"));
        let line = format!(
            "{folder}/  {} files  {}\n",
            files.len(),
            names.collect::<Vec<_>>().join(", ")
        );
        if text.len() + line.len() > MOST {
            break;
        }
        text += &line;
    }
    text
}

fn by_file(of: usize, files: &[&Source], weights: &Weights) -> (serde_json::Value, String) {
    let mut ranked: Vec<_> = (files.iter())
        .filter(|file| !file.code.declares.is_empty())
        .map(|file| (weights.best(file, PER_FILE), *file))
        .collect();
    // Two of the same weight stay in the order of their names.
    ranked.sort_by_key(|((weight, _), _)| Reverse(*weight));
    let (mut text, mut shown) = (String::new(), 0);
    for ((_, mut best), file) in ranked {
        best.sort_by_key(|d| d.line);
        let mut part = format!("{}\n", file.file);
        for d in best {
            part += &format!("{:>5}  {}  ·{}\n", d.line, d.text, weights.of_one(file, d));
        }
        if text.len() + part.len() > MOST {
            break;
        }
        text += &part;
        shown += 1;
    }
    (json!({ "code_files": of, "shown": shown }), text)
}
