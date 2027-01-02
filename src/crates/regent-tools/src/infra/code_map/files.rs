//! The code of a project, as it is now. Each file is read once and again when it
//! has changed: the map is never older than the files, and a second look at a big
//! project takes a fraction of the first.

use crate::domain::declarations::{Declaration, declared_in, language_of};
use crate::domain::entities::Seal;
use crate::infra::search::Here;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

/// What no person wrote, or not for this project.
const SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "out",
    "coverage",
    "__pycache__",
    "venv",
    "bin",
    "obj",
    "Pods",
];
const MOST_FILES: usize = 20_000;
const MOST_BYTES: u64 = 500_000;
/// Files that are kept in mind, of all projects together.
const KEPT: usize = 60_000;

/// What was read of one file.
pub(super) struct Code {
    pub language: usize,
    pub lines: usize,
    pub declares: Vec<Declaration>,
    /// The names its code uses, each once, as numbers and in order.
    words: Vec<u64>,
}

/// One file as the model sees it.
pub(super) struct Source {
    pub file: String,
    pub path: PathBuf,
    pub code: Arc<Code>,
}

impl Source {
    pub fn uses(&self, name: u64) -> bool {
        self.code.words.binary_search(&name).is_ok()
    }

    pub fn words(&self) -> &[u64] {
        &self.code.words
    }
}

/// A name as a number: a big project has millions of words.
pub(super) fn number(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

type Stamp = (Option<SystemTime>, u64);

/// What has been read so far, with when it was written.
#[derive(Default)]
pub(super) struct Shelf(Mutex<HashMap<PathBuf, (Stamp, Arc<Code>)>>);

impl Shelf {
    pub fn read_all(&self, root: &Path, here: &Here, seal: Option<&Seal>) -> Vec<Source> {
        let walker = walkdir::WalkDir::new(root).sort_by_file_name().into_iter();
        let ours = walker.filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            // `.github` and `.venv` alike; the root itself may have such a name.
            let hidden = name.starts_with('.') || SKIP_DIRS.contains(&name.as_ref());
            let skipped = entry.depth() > 0 && entry.file_type().is_dir() && hidden;
            !(skipped || seal.is_some_and(|seal| seal.seals_below(entry.path())))
        });
        let code = ours.flatten().filter_map(|entry| {
            let language = language_of(entry.path().extension()?.to_str()?)?;
            let about = entry
                .metadata()
                .ok()
                .filter(|m| m.is_file() && m.len() <= MOST_BYTES)?;
            let code = self.read(entry.path(), (about.modified().ok(), about.len()), language)?;
            Some(Source {
                file: here.shown(entry.path()),
                path: entry.into_path(),
                code,
            })
        });
        code.take(MOST_FILES).collect()
    }

    fn read(&self, path: &Path, stamp: Stamp, language: usize) -> Option<Arc<Code>> {
        let all = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((then, code)) = all().get(path)
            && *then == stamp
        {
            return Some(Arc::clone(code));
        }
        let text = std::fs::read_to_string(path).ok()?;
        let code = Arc::new(Code {
            language,
            lines: text.lines().count(),
            declares: declared_in(language, &text),
            words: words(&text, path.extension().is_some_and(|end| end == "rs")),
        });
        let mut all = all();
        if all.len() >= KEPT {
            all.clear();
        }
        all.insert(path.to_path_buf(), (stamp, Arc::clone(&code)));
        Some(code)
    }
}

/// The names a file's code uses. What stands in a comment or between quotes is
/// plain words, and "which" and "only" are names somewhere too.
fn words(text: &str, rust: bool) -> Vec<u64> {
    let other = |c: char| !(c.is_alphanumeric() || c == '_' || c == '$');
    // Rust writes `'a` for something else.
    let quotes: &[char] = if rust { &['"'] } else { &['"', '\'', '`'] };
    let mut found = Vec::new();
    for line in text.lines() {
        let start = line.trim_start();
        let note = start.starts_with(['*', '#']) && !start.starts_with("#define");
        if note || start.starts_with("--") {
            continue;
        }
        let code = line.find("//").map_or(line, |at| &line[..at]);
        let code = code.split(quotes).step_by(2);
        let names = code.flat_map(|part| part.split(other));
        found.extend(names.filter(|word| word.len() > 2).map(number));
    }
    found.sort_unstable();
    found.dedup();
    found
}
