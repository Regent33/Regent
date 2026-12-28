//! The record of every `HcsGrantVmAccess` the VM tier made
//! (`$REGENT_HOME/sandbox/vm/grants.json`, under `grants.lock`), so no grant
//! outlives its session. Each grant adds two Full-control ACEs (inherited by
//! everything under a folder): one for `NT VIRTUAL MACHINE\<id>` and one for
//! a capability SID `S-1-15-3-1024-...` that every VM's grant shares, and HCS
//! never takes them away by itself (spike, 2026-11-20).
//!
//! - A session grants once, under one VM id it reuses for every restart, so
//!   an idle stop and the next start walk nothing (lead ruling, V2 fix 1).
//! - A grant is recorded, with its holder (a process and its start time),
//!   before it is made, so a crash mid-grant is swept.
//! - Session end revokes the session's grants. `sweep` (before every start)
//!   revokes those whose holder died: a Regent that died took its VM with it
//!   (the VM ends with its last handle), but not the ACEs.
//!   `HcsRevokeVmAccess` works after the VM is gone (measured). `remove`
//!   revokes everything.
//! - Every walk holds `grants.lock`: each grant or revoke rewrites each DACL
//!   it reaches (read, change, write), and two walks over the same file (all
//!   sessions share the kernel and initrd) could lose an ACE or bring back a
//!   revoked one. Walks now happen only at session start and end.
//! - Revoking one VM also drops the capability ACE the others share; a VM
//!   still running on that path keeps working on its own ACE (measured:
//!   `a_second_vm_on_the_same_workspace_keeps_working_when_the_first_stops`).

use super::journal::Holder;
use super::lockfile::{self, FileLock};
use super::vm_api::{Api, Listed};
use super::vm_disk::{self, Disk};
use super::vm_doc::{created_paths, vm_dir};
use serde::{Deserialize, Serialize};
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    grants: Vec<Grant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Grant {
    pub vm: String,
    pub path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<Disk>,
    /// Older Regent versions recorded only the VM id and path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    holder: Option<Holder>,
}

pub(super) struct Locked {
    file: PathBuf,
    _lock: FileLock,
    record: Record,
}

pub(super) fn validate_paths(regent_home: &Path) -> io::Result<()> {
    // Check parents first. A redirected journal or image must not turn a
    // grant, revocation or uninstall into an operation on another profile.
    for path in std::iter::once(regent_home.join("sandbox"))
        .chain(created_paths(regent_home).into_iter().rev())
    {
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 => {
                return Err(io::Error::other("refusing a redirected VM state path"));
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// Only a missing journal is empty. Never discard evidence of a grant on
/// an I/O or decoding failure. The image installer owns the VM directory.
pub(super) fn open(regent_home: &Path) -> io::Result<Locked> {
    validate_paths(regent_home)?;
    let dir = vm_dir(regent_home);
    lockfile::state_dir(regent_home)?;
    let lock = lockfile::lock(&dir.join("grants.lock"), lockfile::WAIT)?;
    let file = dir.join("grants.json");
    let record = match std::fs::read(&file) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid VM grant journal: {e}"),
            )
        })?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Record::default(),
        Err(e) => return Err(e),
    };
    Ok(Locked {
        file,
        _lock: lock,
        record,
    })
}

impl Locked {
    pub(super) fn grants(&self) -> &[Grant] {
        &self.record.grants
    }

    /// Written through a temp file, so a crash leaves the old record.
    fn save(&self) -> io::Result<()> {
        let tmp = self.file.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(&self.record).map_err(io::Error::other)?;
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &self.file)
    }
}

/// Records, then makes, `vm`'s grant on each path. On an error some may be
/// made: the caller revokes.
pub(super) fn grant(api: &Api, regent_home: &Path, vm: &str, paths: &[PathBuf]) -> io::Result<()> {
    let mut locked = open(regent_home)?;
    let holder = Some(Holder::mine());
    let path = vm_disk::path(&vm_dir(regent_home), vm)?;
    let pending_index = locked.record.grants.len();
    let pending = locked.reserve(vm, &path)?;
    let disk = pending.create(&path)?;
    locked.record.grants[pending_index].disk = Some(disk.clone());
    locked.record.grants.extend(paths.iter().map(|p| Grant {
        vm: vm.to_string(),
        path: p.clone(),
        disk: None,
        holder,
    }));
    locked.save()?;
    let _guard = disk.pin(&path, false)?;
    api.grant(vm, &path)?;
    paths.iter().try_for_each(|p| api.grant(vm, p))
}

/// Revokes `vm`'s grants; returns those taken away. Nothing recorded for it
/// (`remove` already swept it) touches no file.
pub(super) fn revoke(api: &Api, regent_home: &Path, vm: &str) -> io::Result<Vec<Grant>> {
    if !vm_dir(regent_home).try_exists()? {
        return Ok(Vec::new());
    }
    open(regent_home)?.revoke_where(|g| g.vm == vm, |g| api.revoke(&g.vm, &g.path))
}

impl Grant {
    fn expired(&self, live: &[Listed]) -> bool {
        match self.holder {
            Some(holder) => !holder.alive(),
            None => !live.iter().any(|vm| vm.id.eq_ignore_ascii_case(&self.vm)),
        }
    }
}

/// A live session keeps its grant even while idle. With legacy records, the
/// HCS list is the only evidence of liveness. A failed query must abort.
pub(super) fn sweep(api: &Api, regent_home: &Path) -> io::Result<Vec<Grant>> {
    let mut locked = open(regent_home)?;
    let live = if locked.grants().iter().any(|g| g.holder.is_none()) {
        api.list()?
    } else {
        Vec::new()
    };
    locked.revoke_where(|g| g.expired(&live), |g| api.revoke(&g.vm, &g.path))
}

impl Locked {
    // Record a unique VHDX id before Windows creates the disk. Until the
    // grant is finalized, cleanup requires this id and refuses other files.
    fn reserve(&mut self, vm: &str, path: &Path) -> io::Result<Disk> {
        if path.try_exists()? {
            return Err(io::Error::other("VM disk already exists"));
        }
        let pending = Disk::reserve()?;
        self.record.grants.push(Grant {
            vm: vm.to_owned(),
            path: path.to_path_buf(),
            disk: Some(pending.clone()),
            holder: Some(Holder::mine()),
        });
        self.save()?;
        Ok(pending)
    }

    pub(super) fn revoke_where(
        &mut self,
        pick: impl Fn(&Grant) -> bool,
        revoke: impl Fn(&Grant) -> io::Result<()>,
    ) -> io::Result<Vec<Grant>> {
        let dir = self
            .file
            .parent()
            .ok_or_else(|| io::Error::other("invalid VM journal path"))?;
        let mut done = Vec::new();
        let mut changed = false;
        self.record.grants.retain_mut(|g| {
            if !pick(g) {
                return true;
            }
            changed = true;
            // An owned disk is disposable. Delete that file by verified
            // handle, including its VM ACL. Never delete any ordinary grant.
            let result = match &g.disk {
                Some(disk) => vm_disk::path(dir, &g.vm).and_then(|p| {
                    if p == g.path {
                        disk.discard(&p)
                    } else {
                        Err(io::Error::other("invalid journaled VM disk location"))
                    }
                }),
                None => revoke(g),
            };
            if let Err(e) = result
                && !matches!(g.path.try_exists(), Ok(false))
            {
                // Retry on the next sweep even if Regent is still running.
                tracing::warn!(vm = %g.vm, path = %g.path.display(), "VM access not revoked: {e}");
                g.holder = None;
                return true;
            }
            done.push(g.clone());
            false
        });
        if changed {
            self.save()?;
        }
        Ok(done)
    }
}

#[cfg(test)]
#[path = "vm_grants_tests.rs"]
mod tests;
