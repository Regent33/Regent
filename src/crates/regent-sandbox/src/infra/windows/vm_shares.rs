//! Validate the workspace root before HCS is allowed to grant or mount them.

use crate::domain::policy::Roots;
use crate::domain::signins::signins;
use crate::domain::vm::VmSpec;
use crate::domain::{defaults, open_roots, paths};
use std::io;
use std::path::{Path, PathBuf};

fn directory(path: &Path) -> io::Result<PathBuf> {
    if !path.is_absolute() || paths::is_unc(path) || !path.is_dir() {
        return Err(io::Error::other("the VM needs an existing local directory"));
    }
    let canonical = path.canonicalize()?;
    let text = canonical
        .to_str()
        .ok_or_else(|| io::Error::other("invalid VM path"))?;
    let resolved = PathBuf::from(paths::normalize(text));
    if paths::is_unc(&resolved) {
        return Err(io::Error::other("the VM needs a local directory"));
    }
    Ok(resolved)
}

pub(super) fn resolve(home: &Path, spec: &VmSpec) -> io::Result<VmSpec> {
    let user = std::env::home_dir().ok_or_else(|| io::Error::other("no Windows home folder"))?;
    let roots = Roots {
        home: directory(&user)?,
        regent_home: directory(home)?,
        workspace: directory(&spec.workspace)?,
        turn_tmp: PathBuf::new(),
    };
    check(&roots)?;
    Ok(VmSpec {
        workspace: roots.workspace,
        ..spec.clone()
    })
}

fn check(roots: &Roots) -> io::Result<()> {
    let mut homes = defaults::regent_homes(roots);
    let mut denied = signins(&roots.home);
    denied.push(roots.regent_home.join("sandbox"));
    // A junction can move a protected directory elsewhere. Refuse both the
    // resolved target and a share containing its original location.
    for entries in [&mut homes, &mut denied] {
        for i in 0..entries.len() {
            let target = paths::resolve_root(&entries[i]);
            if target != entries[i] {
                entries.push(target);
            }
        }
    }
    {
        let share = &roots.workspace;
        if let Some(reason) = open_roots::unsafe_root(share, &roots.home, &homes) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, reason));
        }
        if denied
            .iter()
            .any(|path| paths::within(share, path) || paths::within(path, share))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the VM share overlaps a protected path",
            ));
        }
    }
    Ok(())
}

/// HCS grants walk a whole tree. Do not grant a linked file outside it or
/// follow a nested junction. The guest cannot add a link to a read-only share.
pub(super) fn check_tree(root: &Path) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(io::Error::other(
                    "the VM workspace contains a redirected path",
                ));
            }
            if meta.is_dir() {
                todo.push(entry.path());
            } else {
                super::super::vm_image::pin(&entry.path(), false)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_protected_folder_stays_private_when_redirected() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let target = dir.path().join("private");
        std::fs::create_dir(&home).unwrap();
        std::fs::create_dir(&target).unwrap();
        let result = std::process::Command::new("cmd")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(home.join(".ssh"))
            .arg(&target)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let roots = Roots {
            home: directory(&home).unwrap(),
            regent_home: home.join(".regent"),
            workspace: directory(&target).unwrap(),
            turn_tmp: dir.path().join("turn"),
        };
        assert_eq!(
            check(&roots).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn the_vm_share_refuses_profile_roots_and_protected_state() {
        let safe = Roots {
            home: r"C:\Users\owner".into(),
            regent_home: r"D:\profiles\Regent".into(),
            workspace: r"D:\code\project".into(),
            turn_tmp: r"C:\Users\owner\AppData\Local\Temp\turn".into(),
        };
        check(&safe).unwrap();
        for path in [
            r"C:\",
            r"D:\profiles",
            r"D:\profiles\Regent",
            r"D:\profiles\Regent\sandbox\vm",
            r"C:\Users\owner",
            r"C:\Users\owner\.ssh",
            r"C:\Windows\System32",
        ] {
            let workspace = Roots {
                workspace: path.into(),
                ..safe.clone()
            };
            assert!(check(&workspace).is_err(), "{path}");
        }
    }
}
