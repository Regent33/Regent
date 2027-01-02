//! Programs in a project keep their rights (2027-01-02).
//!
//! The folder wears Low while a sandbox holds it, else its commands couldn't
//! write there, and everything in it inherits that. But Windows starts a
//! program at the level of its file. So whatever you or your editor started
//! from a project while Regent worked in it, and for a minute after, ran with
//! few rights and couldn't save its settings. No mark allows both (measured),
//! so programs wear none, as anywhere else. Only while a command runs do they
//! wear Low again, because a linker writes over the old one.
//!
//! shortcut: what you start in the very moment in which a command runs is still
//! low, and two Regents that build in one folder at once take the mark from
//! each other. Worth more only if somebody meets it.

use super::program_files::{below, is_program, wear_all};
use super::watch::Watch;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

/// A command that still runs after this builds nothing any more: a server.
pub(super) const A_SERVER: Duration = Duration::from_secs(600);

const NOTHING: &str = "S:";
/// As if inherited, so it goes with the folder's own, after a crash too.
const LOW: &str = "S:(ML;ID;NW;;;LW)";
/// What is installed there is only ever replaced as a whole.
const INSTALLED: [&str; 3] = ["node_modules", ".venv", "venv"];

/// Those of one folder, shared by all sandboxes of this process that hold it.
pub(super) struct Programs {
    /// As Windows itself spells it.
    root: PathBuf,
    known: Mutex<Known>,
    /// `None` where Windows can't watch, as on some network drives.
    watch: Mutex<Option<Watch>>,
}

/// So many of them, the newest, can be written over. Each costs about half a
/// millisecond under a virus scanner, and a big project has thousands.
const NEWEST: usize = 400;

#[derive(Default)]
struct Known {
    /// Each with its place in time: what came last is highest.
    all: BTreeMap<PathBuf, usize>,
    /// Those that wear Low, while a command runs.
    low: BTreeSet<PathBuf>,
    /// Commands at work in the folder.
    running: usize,
    /// The next one's place.
    next: usize,
}

static HELD: Mutex<Vec<Weak<Programs>>> = Mutex::new(Vec::new());

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Programs {
    /// Takes the mark from every program below `root`, and from each that comes
    /// for as long as this lives. Walks the whole folder the first time.
    pub fn of(root: &Path) -> Option<Arc<Self>> {
        let root = root.canonicalize().ok()?;
        let mut held = lock(&HELD);
        held.retain(|one| one.strong_count() > 0);
        if let Some(there) = held
            .iter()
            .filter_map(Weak::upgrade)
            .find(|one| one.root == root)
        {
            return Some(there);
        }
        let new = Arc::new(Self {
            root,
            known: Mutex::default(),
            watch: Mutex::default(),
        });
        // Watched before it is walked, so that none slips through in between.
        let its = Arc::downgrade(&new);
        let watch = Watch::start(&new.root, move |changed| {
            if let Some(programs) = its.upgrade() {
                programs.came(changed.as_deref());
            }
        });
        match watch {
            Ok(watch) => *lock(&new.watch) = Some(watch),
            Err(error) => tracing::warn!(%error, "sandbox: new programs in a project stay low"),
        }
        new.came(None);
        held.push(Arc::downgrade(&new));
        Some(new)
    }

    /// Something has appeared at `path`; `None`: more than Windows could say.
    fn came(&self, path: Option<&Path>) {
        let mut found = match path {
            Some(path) if !is_program(path) && !path.is_dir() => return,
            path => below(path.unwrap_or(&self.root)),
        };
        found.sort_by_cached_key(|one| one.metadata().and_then(|about| about.modified()).ok());
        let mut known = lock(&self.known);
        if known.running == 0 {
            wear_all(&self.root, &found, NOTHING);
        } else {
            known.low.extend(found.iter().cloned());
        }
        let next = known.next;
        known.next += found.len();
        known.all.extend(found.into_iter().zip(next..));
    }

    /// The newest that something could write over go low.
    fn go_low(&self, known: &mut Known) {
        let installed = |one: &Path| {
            let mut parts = one.strip_prefix(&self.root).unwrap_or(one).iter();
            parts.any(|part| INSTALLED.iter().any(|name| part == *name))
        };
        let mut built: Vec<_> = known
            .all
            .iter()
            .filter(|(one, _)| !installed(one))
            .collect();
        built.sort_by_key(|(_, place)| std::cmp::Reverse(**place));
        let built: Vec<PathBuf> = built
            .into_iter()
            .take(NEWEST)
            .map(|(one, _)| one.clone())
            .collect();
        for gone in wear_all(&self.root, &built, LOW) {
            known.all.remove(&gone);
        }
        known.low.extend(built);
    }

    fn come_back(&self, known: &mut Known) {
        let low: Vec<PathBuf> = std::mem::take(&mut known.low).into_iter().collect();
        for gone in wear_all(&self.root, &low, NOTHING) {
            known.all.remove(&gone);
        }
    }
}

/// A command at work in these folders, until it is dropped.
pub(super) struct Work(Vec<Arc<Programs>>);

impl Work {
    pub fn begins(there: &[Arc<Programs>]) -> Self {
        for programs in there {
            let mut known = lock(&programs.known);
            known.running += 1;
            if known.running == 1 {
                programs.go_low(&mut known);
            }
        }
        Self(there.to_vec())
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        for programs in &self.0 {
            let mut known = lock(&programs.known);
            known.running -= 1;
            if known.running == 0 {
                programs.come_back(&mut known);
            }
        }
    }
}
