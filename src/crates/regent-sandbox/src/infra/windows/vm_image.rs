//! Compiled-in Windows x64 boot pins. Neither the source nor the installed
//! directory can supply its own hashes. Hold the verified handles until the
//! guest connects, including after an idle stop.
use super::sys::check;
use super::vm_doc::vm_dir;
use super::vm_grants;
use crate::domain::vm::VmStatus;
use serde::Serialize;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, GetFileInformationByHandle,
};

#[derive(Clone, Copy, Serialize)]
pub struct BootFile {
    pub name: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

pub const BOOT_FILES: [BootFile; 2] = [
    BootFile {
        name: "kernel",
        bytes: 15_876_096,
        sha256: "7fe3edb5b5dd2435545f611607b1c80e0cbc0e92b83e0cc0a25c07dc7d5ecddd",
    },
    BootFile {
        name: "initrd.img",
        bytes: 9_717_680,
        sha256: "a22c02654705351c2e55293194f37b34c65a8d9c1ae08f82c04e9011b105ca9a",
    },
];

/// Directory handles exclude rename/delete. File handles exclude writes too.
pub(super) fn pin(path: &Path, directory: bool) -> io::Result<File> {
    let shares = if directory {
        FILE_SHARE_READ | FILE_SHARE_WRITE
    } else {
        FILE_SHARE_READ
    };
    let file = OpenOptions::new()
        .read(true)
        .share_mode(shares)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || !(if directory {
            meta.is_dir()
        } else {
            meta.is_file()
        })
    {
        return Err(io::Error::other("invalid or redirected VM path"));
    }
    if !directory {
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: file owns the live handle and info is a writable out parameter.
        check(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) })?;
        if info.nNumberOfLinks != 1 {
            return Err(io::Error::other("refusing a hard-linked VM file"));
        }
    }
    Ok(file)
}

impl BootFile {
    pub(super) fn open(self, dir: &Path) -> io::Result<File> {
        self.verified(dir)
            .map_err(|e| io::Error::new(e.kind(), format!("VM image {}: {e}", self.name)))
    }

    fn verified(self, dir: &Path) -> io::Result<File> {
        let mut file = pin(&dir.join(self.name), false)?;
        if file.metadata()?.len() != self.bytes {
            return Err(io::Error::other("size differs from the trusted image"));
        }
        if digest(&mut file)? != self.sha256 {
            return Err(io::Error::other("SHA-256 differs from the trusted image"));
        }
        file.rewind()?;
        Ok(file)
    }
}

pub(super) fn verify(home: &Path) -> io::Result<Vec<File>> {
    vm_grants::validate_paths(home)?;
    let vm = vm_dir(home);
    let dir = vm.join("image");
    let mut guards = super::vm_install::local_dir(home)?;
    guards.extend([
        pin(&home.join("sandbox"), true)?,
        pin(&vm, true)?,
        pin(&dir, true)?,
        pin(&dir.join(super::vm_doc::INSTALLED), false)?,
    ]);
    for entry in BOOT_FILES {
        guards.push(entry.open(&dir)?);
    }
    Ok(guards)
}

pub(super) fn status(home: &Path) -> VmStatus {
    match verify(home) {
        Ok(_) => VmStatus::Ready,
        Err(e) if e.kind() == io::ErrorKind::NotFound => VmStatus::NotSetUp,
        Err(e) => VmStatus::Unavailable(e.to_string()),
    }
}

fn digest(file: &mut File) -> io::Result<String> {
    use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
    // The file length has already matched one of the two small pinned sizes.
    let mut input = vec![0u8; file.metadata()?.len() as usize];
    file.read_exact(&mut input)?;
    let mut hash = [0u8; 32];
    // SAFETY: SHA-256 accepts a null secret. Both buffers are valid for their
    // exact lengths and the Windows pseudo-handle needs no close.
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            std::ptr::null(),
            0,
            input.as_ptr(),
            input.len() as u32,
            hash.as_mut_ptr(),
            hash.len() as u32,
        )
    };
    if status < 0 {
        return Err(io::Error::other(format!("SHA-256 failed ({status:#x})")));
    }
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SMALL: BootFile = BootFile {
        name: "test.bin",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    };

    #[test]
    fn only_an_unchanged_single_link_regular_file_is_usable() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = root.join(SMALL.name);
        for bytes in ["", "abcd", "abx"] {
            fs::write(&path, bytes).unwrap();
            assert!(SMALL.open(root).is_err());
        }
        fs::write(&path, b"abc").unwrap();
        let guard = SMALL.open(root).unwrap();
        assert!(fs::write(&path, "xxx").is_err());
        assert!(fs::rename(&path, root.join("other")).is_err());
        drop(guard);
        fs::hard_link(&path, root.join("link")).unwrap();
        assert!(SMALL.open(root).is_err());
    }

    #[test]
    fn inspecting_a_fresh_profile_never_creates_state() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(status(tmp.path()), VmStatus::NotSetUp);
        assert!(!tmp.path().join("sandbox").exists());
    }
}
