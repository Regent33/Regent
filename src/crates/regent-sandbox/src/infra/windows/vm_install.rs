//! Offline setup for Windows x64. The owner supplies a local directory with
//! the two pinned files. No network, feature installation or WSL changes.
use super::lockfile;
use super::vm_doc::{INSTALLED, vm_dir};
use super::vm_grants;
use super::vm_hcs::HcsHost;
use super::vm_image::{BOOT_FILES, pin};
use crate::domain::run::SandboxError;
use crate::domain::vm::VmStatus;
use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, Prefix};

impl HcsHost {
    pub fn sweep(home: &Path) -> Result<usize, SandboxError> {
        if !vm_dir(home).join("grants.json").try_exists()? {
            return Ok(0);
        }
        let api = super::vm_api::api().map_err(SandboxError::Unavailable)?;
        Ok(vm_grants::sweep(api, home)?.len())
    }

    pub fn installed(home: &Path) -> bool {
        vm_dir(home)
            .join("image")
            .join(super::vm_doc::INSTALLED)
            .is_file()
    }

    pub fn uninstall(home: &Path) -> Result<crate::RemoveReport, SandboxError> {
        super::vm_remove::remove(home)
    }

    /// Blocking. Only call after the owner reviews the source and both pins.
    pub fn setup(home: &Path, source: &Path) -> Result<(), SandboxError> {
        if !cfg!(target_arch = "x86_64") {
            return Err(SandboxError::Unavailable(
                "the guest requires Windows x64".into(),
            ));
        }
        if let VmStatus::Unavailable(why) = Self::platform() {
            return Err(SandboxError::Unavailable(why));
        }
        let _source = local_dir(source)?;
        let mut inputs = BOOT_FILES
            .iter()
            .map(|entry| entry.open(source))
            .collect::<io::Result<Vec<_>>>()?;
        let _home = local_dir(home)?;
        vm_grants::validate_paths(home)?;
        let sandbox = lockfile::state_dir(home)?;
        let _sandbox = pin(&sandbox, true)?;
        let dir = vm_dir(home);
        if let Err(e) = fs::create_dir(&dir)
            && e.kind() != io::ErrorKind::AlreadyExists
        {
            return Err(e.into());
        }
        let _dir = pin(&dir, true)?;
        let locked = vm_grants::open(home)?;
        let image = dir.join("image");
        if !locked.grants().is_empty() || image.try_exists()? {
            return Err(SandboxError::Refused(
                "VM state already exists. Review it before reinstalling.".into(),
            ));
        }
        let staging = dir.join("image.install");
        fs::create_dir(&staging)?;
        let stage_guard = pin(&staging, true)?;
        let mut created = Vec::new();
        let result = (|| -> io::Result<()> {
            for (entry, input) in BOOT_FILES.iter().zip(&mut inputs) {
                let path = staging.join(entry.name);
                let mut out = File::create_new(&path)?;
                created.push(path);
                io::copy(input, &mut out)?;
                out.sync_all()?;
                drop(out);
                entry.open(&staging)?;
            }
            let marker = staging.join(INSTALLED);
            let file = File::create_new(&marker)?;
            created.push(marker);
            file.sync_all()?;
            Ok(())
        })();
        drop(stage_guard);
        if let Err(e) = result.and_then(|()| fs::rename(&staging, &image)) {
            // Never recursively delete a staging folder with unknown contents.
            for path in created {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_dir(staging);
            return Err(e.into());
        }
        Ok(())
    }
}

/// Disallow shares, device paths, parent traversal and junctions before
/// opening any input. Hold every ancestor until the copy is published.
pub(super) fn local_dir(path: &Path) -> io::Result<Vec<File>> {
    let mut parts = path.components();
    let disk = matches!(parts.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)));
    if path.parent().is_none()
        || !disk
        || !matches!(parts.next(), Some(Component::RootDir))
        || !parts.all(|p| matches!(p, Component::Normal(_)))
    {
        return Err(io::Error::other("the VM requires an absolute local folder"));
    }
    let mut ancestors: Vec<_> = path.ancestors().collect();
    ancestors.reverse();
    ancestors.iter().skip(1).map(|p| pin(p, true)).collect()
}
