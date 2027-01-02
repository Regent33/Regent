//! The machine-wide record of workspace grants (sandbox critic C2, I4):
//! `$REGENT_HOME/sandbox/grants.json`, read and written under the lock on
//! `grants.lock` beside it, so every Regent process on this home (the
//! Desktop deacon, the voice server's deacon, the gateway) sees the same
//! holders. A holder is a process (its PID and start time, so a reused PID
//! is not mistaken for it) plus a number per sandbox.
//!
//! The lock is a file no sandbox can open, waited on for a bounded time
//! (sandbox critic r2 I4: a named mutex let a sandbox stall every build).

use super::lockfile::{self, FileLock};
use super::spec::fresh_seed;
use super::sys::Handle;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use windows_sys::Win32::Foundation::{FILETIME, STILL_ACTIVE};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, GetProcessTimes, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Journal {
    pub grants: Vec<Entry>,
    #[serde(default)]
    pub seeds: Vec<Seed>,
}

/// A workspace's SID seed (sandbox critic r2 M7): drawn at random the first
/// time and kept, so every sandbox on the workspace in any process shares
/// its grant, and never one another workspace's record holds (a hash of the
/// path could collide).
///
/// ponytail: one record per workspace ever sandboxed, never pruned; drop
/// the records of folders gone at `sweep` if the journal ever grows large.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Seed {
    pub workspace: PathBuf,
    pub seed: [u32; 3],
}

/// One writable root granted to one workspace SID.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Entry {
    pub path: PathBuf,
    pub sid: String,
    pub holders: Vec<Holder>,
    /// The folder a session works in, not its temp or tool cache.
    #[serde(default)]
    pub workspace: bool,
    /// What in it was marked besides (`own_rights.rs`); `None`: not looked at.
    #[serde(default)]
    pub own_rights: Option<Vec<PathBuf>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Holder {
    pub pid: u32,
    /// The process's start time, in FILETIME units.
    pub started: u64,
    pub seq: u64,
}

static SEQ: AtomicU64 = AtomicU64::new(0);

impl Holder {
    /// A new holder for this process.
    pub fn mine() -> Self {
        // SAFETY: the pseudo-handle of our own process needs no closing.
        let started = start_time(unsafe { GetCurrentProcess() }).unwrap_or(0);
        Self {
            pid: std::process::id(),
            started,
            seq: SEQ.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// Whether its process still runs (and is the same process).
    pub fn alive(&self) -> bool {
        // SAFETY: plain handle use; the handle is closed by `Handle`.
        let h = Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, self.pid) });
        if h.0.is_null() {
            return false;
        }
        let mut code = 0u32;
        // SAFETY: a live process handle.
        let running =
            unsafe { GetExitCodeProcess(h.0, &mut code) } != 0 && code == STILL_ACTIVE as u32;
        running && start_time(h.0) == Some(self.started)
    }
}

fn start_time(process: windows_sys::Win32::Foundation::HANDLE) -> Option<u64> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: valid out-pointers; the handle allows limited queries.
    let ok = unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) };
    (ok != 0).then(|| (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
}

impl Journal {
    pub fn entry(&mut self, path: &Path, sid: &str) -> &mut Entry {
        let i = match self.find(path, sid) {
            Some(i) => i,
            None => {
                self.grants.push(Entry {
                    path: path.to_path_buf(),
                    sid: sid.to_string(),
                    holders: Vec::new(),
                    workspace: false,
                    own_rights: None,
                });
                self.grants.len() - 1
            }
        };
        &mut self.grants[i]
    }

    pub fn find(&self, path: &Path, sid: &str) -> Option<usize> {
        self.grants
            .iter()
            .position(|e| e.sid == sid && e.path.as_os_str().eq_ignore_ascii_case(path.as_os_str()))
    }

    /// The workspace's seed: its recorded one, unless another workspace's
    /// record holds it too (a forced collision), else a `draw` no record
    /// holds. Paths compare without case, as Windows names do.
    pub fn seed(&mut self, workspace: &Path, mut draw: impl FnMut() -> [u32; 3]) -> [u32; 3] {
        let key = workspace.to_string_lossy().to_lowercase();
        let same = |s: &Seed| s.workspace.to_string_lossy().to_lowercase() == key;
        let taken = |seeds: &[Seed], seed| seeds.iter().any(|s| s.seed == seed && !same(s));
        let mine = self.seeds.iter().find(|s| same(s)).map(|s| s.seed);
        if let Some(seed) = mine.filter(|s| !taken(&self.seeds, *s)) {
            return seed;
        }
        self.seeds.retain(|s| !same(s));
        let seed = loop {
            let s = draw();
            if !taken(&self.seeds, s) {
                break s;
            }
        };
        self.seeds.push(Seed {
            workspace: workspace.to_path_buf(),
            seed,
        });
        seed
    }
}

/// The workspace's SID seed ([`Journal::seed`]), drawn and recorded under
/// the lock the first time.
pub(super) fn workspace_seed(regent_home: &Path, workspace: &Path) -> io::Result<[u32; 3]> {
    let mut locked = lock(regent_home)?;
    let mut drawn = false;
    let seed = locked.journal.seed(workspace, || {
        drawn = true;
        fresh_seed()
    });
    if drawn {
        locked.save()?;
    }
    Ok(seed)
}

/// The journal, held under its lock until dropped.
pub(super) struct Locked {
    file: PathBuf,
    _lock: FileLock,
    pub journal: Journal,
}

/// Waits (at most [`lockfile::WAIT`], then a `TimedOut` error) for the
/// lock, then reads the journal (empty when missing or unreadable: a broken
/// record must not keep sandboxes from starting). A holder that died
/// mid-write left the old journal: it is written through a temp file.
pub(super) fn lock(regent_home: &Path) -> io::Result<Locked> {
    let dir = lockfile::state_dir(regent_home)?;
    let lock = lockfile::lock(&dir.join("grants.lock"), lockfile::WAIT)?;
    let file = dir.join("grants.json");
    let journal = std::fs::read(&file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    Ok(Locked {
        file,
        _lock: lock,
        journal,
    })
}

impl Locked {
    /// Writes the journal through a temp file, so a crash leaves the old one.
    pub fn save(&self) -> io::Result<()> {
        let tmp = self.file.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(&self.journal).map_err(io::Error::other)?;
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &self.file)
    }
}

#[cfg(test)]
#[path = "tests/journal.rs"]
mod tests;
