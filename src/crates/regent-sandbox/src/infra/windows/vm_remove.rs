//! "Remove the VM sandbox": stops the VMs recorded in this profile,
//! revokes every recorded grant, and deletes
//! `$REGENT_HOME/sandbox/vm`, naming each thing it removed. The VM tier
//! writes nowhere else.

use super::vm_api::{Listed, api};
use super::vm_doc::{OWNER, created_paths, vm_dir};
use super::vm_grants;
use crate::domain::run::SandboxError;
use crate::domain::vm::RemoveReport;
use std::io;
use std::path::Path;

fn owned(vm: &Listed, grants: &[vm_grants::Grant]) -> bool {
    vm.owner == OWNER && grants.iter().any(|g| g.vm.eq_ignore_ascii_case(&vm.id))
}

/// Keep the journal locked until removal finishes, so creation and removal
/// agree on which compute systems belong to this profile.
pub(super) fn remove(home: &Path) -> Result<RemoveReport, SandboxError> {
    let dir = vm_dir(home);
    if !dir.try_exists()? {
        return Ok(RemoveReport::default());
    }
    let mut removed = Vec::new();
    let mut locked = vm_grants::open(home)?;
    let image = dir.join("image");
    if image.try_exists()?
        && super::vm_image::pin(&image.join(super::vm_doc::INSTALLED), false).is_err()
    {
        return Err(SandboxError::Refused(
            "This image has no Regent installation record. Its files were kept.".into(),
        ));
    }
    if !locked.grants().is_empty() {
        let api = api().map_err(SandboxError::Unavailable)?;
        for vm in api.list()?.iter().filter(|vm| owned(vm, locked.grants())) {
            api.open(&vm.id)?.terminate()?;
            removed.push(format!("VM {}", vm.id));
        }
        for g in locked.revoke_where(|_| true, |g| api.revoke(&g.vm, &g.path))? {
            if g.disk.is_some() {
                removed.push(g.path.display().to_string());
            } else {
                removed.push(format!("VM {} access to {}", g.vm, g.path.display()));
            }
        }
        if !locked.grants().is_empty() {
            return Err(SandboxError::Channel(format!(
                "{} VM grants could not be revoked, retaining the journal",
                locked.grants().len()
            )));
        }
    }
    removed.extend(delete_owned_paths(home)?);
    Ok(RemoveReport { removed })
}

/// The inventory is in child-first order. An unexpected file leaves its
/// directory intact instead of being swept up in a recursive deletion.
fn delete_owned_paths(home: &Path) -> io::Result<Vec<String>> {
    let mut out = Vec::new();
    for path in created_paths(home) {
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => std::fs::remove_dir(&path)?,
            Ok(_) => std::fs::remove_file(&path)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        }
        out.push(path.display().to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_requires_both_the_regent_owner_and_a_profile_grant() {
        let grants =
            serde_json::from_str::<Vec<vm_grants::Grant>>(r#"[{"vm":"abc","path":"C:\\work"}]"#)
                .unwrap();
        let listed = |id: &str, owner: &str| Listed {
            id: id.into(),
            owner: owner.into(),
        };
        assert!(owned(&listed("ABC", OWNER), &grants));
        assert!(!owned(&listed("another-profile", OWNER), &grants));
        assert!(!owned(&listed("abc", "another-app"), &grants));
        assert!(!owned(&listed("abc", OWNER), &[]));
    }

    #[test]
    fn removal_never_deletes_an_unrecognized_file() {
        let home = tempfile::tempdir().unwrap();
        let vm = vm_dir(home.path());
        std::fs::create_dir_all(&vm).unwrap();
        let other = vm.join("not-regents-file");
        std::fs::write(&other, b"keep").unwrap();
        assert!(remove(home.path()).is_err());
        assert_eq!(std::fs::read(other).unwrap(), b"keep");
    }

    #[test]
    fn removal_requires_an_installation_record_before_deleting_an_image() {
        let home = tempfile::tempdir().unwrap();
        let dir = vm_dir(home.path()).join("image");
        std::fs::create_dir_all(&dir).unwrap();
        let kernel = dir.join("kernel");
        std::fs::write(&kernel, b"keep").unwrap();
        assert!(remove(home.path()).is_err());
        assert_eq!(std::fs::read(kernel).unwrap(), b"keep");
    }

    #[test]
    fn removal_keeps_the_image_and_a_corrupt_journal_together() {
        let home = tempfile::tempdir().unwrap();
        let dir = vm_dir(home.path());
        std::fs::create_dir_all(dir.join("image")).unwrap();
        let file = dir.join("grants.json");
        std::fs::write(&file, b"{").unwrap();
        assert!(remove(home.path()).is_err());
        assert_eq!(std::fs::read(file).unwrap(), b"{");
        assert!(dir.join("image").exists());
    }
}
