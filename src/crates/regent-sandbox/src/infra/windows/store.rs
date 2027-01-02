//! The protect snapshot on disk (sandbox critic r2 CR2, I1): one per
//! workspace, shared by every Regent process on the home, kept under
//! `$REGENT_HOME/sandbox/protect/<key>/` beside the grant journal, where no
//! sandbox can read it:
//! - `lock`: held while anyone reads or changes the rest;
//! - `holders.json`: the commands running in the workspace, in any process;
//! - `manifest.json`: the writable roots, and what stood in their protected
//!   paths before the first of those commands;
//! - `copy/<root>/<path>`: a copy of each protected file, to put back.
//!
//! The deacon's start-up sweep replays one a crash left.

use super::journal::Holder;
use super::lockfile::{self, FileLock};
use super::spec::stable_hash;
use super::walk::{self, Tree};
use crate::infra::nested::Nested;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) struct Store {
    pub dir: PathBuf,
}

/// One writable root and the protected names looked for in it.
pub(super) type Root = (PathBuf, Vec<String>);

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Manifest {
    pub roots: Vec<Root>,
    /// One per root: what stood there while no command ran.
    pub trees: Vec<Tree>,
    /// The repositories noted inside the workspace's own by then.
    #[serde(default)]
    pub nested: Nested,
    /// The links in the workspace's `.git` by then.
    #[serde(default)]
    pub links: Vec<PathBuf>,
}

impl Manifest {
    pub fn new(roots: Vec<Root>) -> Self {
        let trees = vec![Tree::new(); roots.len()];
        Self {
            roots,
            trees,
            nested: Nested::default(),
            links: Vec::new(),
        }
    }
}

impl Store {
    /// The store of `workspace`, made if missing. A hash collision with
    /// another workspace moves on to the next key.
    pub fn open(regent_home: &Path, workspace: &Path) -> io::Result<Self> {
        let base = lockfile::state_dir(regent_home)?.join("protect");
        let key = workspace.to_string_lossy().to_lowercase();
        for salt in 0u64.. {
            let dir = base.join(format!("{:016x}", stable_hash(&key, salt)));
            let mark = dir.join("workspace");
            match fs::read_to_string(&mark) {
                Ok(owner) if owner == key => return Ok(Self { dir }),
                Ok(_) => continue,
                Err(_) => {
                    fs::create_dir_all(&dir)?;
                    fs::write(&mark, &key)?;
                    return Ok(Self { dir });
                }
            }
        }
        unreachable!("u64 salts run out")
    }

    /// Every store on the home (for the start-up sweep).
    pub fn all(regent_home: &Path) -> Vec<Self> {
        let base = regent_home.join("sandbox").join("protect");
        let dirs = fs::read_dir(base).into_iter().flatten().flatten();
        dirs.map(|e| Self { dir: e.path() }).collect()
    }

    pub fn lock(&self) -> io::Result<FileLock> {
        lockfile::lock(&self.dir.join("lock"), lockfile::WAIT)
    }

    /// Empty when missing or unreadable.
    pub fn holders(&self) -> Vec<Holder> {
        read(&self.dir.join("holders.json")).unwrap_or_default()
    }

    pub fn save_holders(&self, holders: &[Holder]) -> io::Result<()> {
        write(&self.dir.join("holders.json"), &holders)
    }

    pub fn manifest(&self) -> Option<Manifest> {
        read(&self.dir.join("manifest.json"))
    }

    pub fn save_manifest(&self, m: &Manifest) -> io::Result<()> {
        write(&self.dir.join("manifest.json"), m)
    }

    /// Where root `i`'s copy of `rel` lives.
    pub fn copy(&self, i: usize, rel: &str) -> PathBuf {
        walk::at(&self.dir.join("copy").join(i.to_string()), rel)
    }

    /// Drops every copy (the roots changed). Copies were capped when made.
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(self.dir.join("copy")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Through a temp file beside it, so a crash leaves the old one.
fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec(value).map_err(io::Error::other)?)?;
    fs::rename(&tmp, path)
}
