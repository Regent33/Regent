//! One dynamically allocated VHDX per session. Only HCS attaches it, never
//! the host OS. Use a journaled file identity to reject a replacement at
//! restart or cleanup, even if it has the same name.
use super::sys::check;
use super::vm_vhd;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FileDispositionInfo, GetFileInformationByHandle, SetFileInformationByHandle,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub(super) enum Disk {
    Ready { volume: u32, index: u64 },
    Creating { token: String },
}

pub(super) fn path(dir: &Path, id: &str) -> io::Result<PathBuf> {
    if id.len() != 36
        || !id.bytes().enumerate().all(|(n, b)| {
            if matches!(n, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(io::Error::other("invalid VM disk id"));
    }
    Ok(dir.join(format!("scratch-{id}.vhdx")))
}

impl Disk {
    pub(super) fn reserve() -> io::Result<Self> {
        Ok(Self::Creating {
            token: super::vm_hcs::new_id()?,
        })
    }

    pub(super) fn create(&self, path: &Path) -> io::Result<Self> {
        let Self::Creating { token } = self else {
            return Err(io::Error::other("scratch disk already initialized"));
        };
        vm_vhd::create(path, token)?;
        self.identify(path)
    }

    fn identify(&self, path: &Path) -> io::Result<Self> {
        let Self::Creating { token } = self else {
            return Ok(self.clone());
        };
        let (_guard, disk) = Self::open(path, 0)?;
        vm_vhd::verify(path, token)?;
        Ok(disk)
    }

    pub(super) fn discard(&self, path: &Path) -> io::Result<()> {
        let disk = self.identify(path)?;
        Self::delete(disk.pin(path, true)?)
    }

    fn open(path: &Path, extra: u32) -> io::Result<(File, Self)> {
        let file = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES | FILE_READ_DATA | extra)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file owns the handle and info is writable.
        check(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) })?;
        if info.nNumberOfLinks != 1 || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("refusing a linked VM disk"));
        }
        let disk = Self::Ready {
            volume: info.dwVolumeSerialNumber,
            index: u64::from(info.nFileIndexHigh) << 32 | u64::from(info.nFileIndexLow),
        };
        Ok((file, disk))
    }

    pub(super) fn pin(&self, path: &Path, remove: bool) -> io::Result<File> {
        let (file, actual) = Self::open(path, if remove { DELETE } else { 0 })?;
        if &actual != self {
            return Err(io::Error::other("the VM disk was replaced"));
        }
        Ok(file)
    }

    pub(super) fn delete(file: File) -> io::Result<()> {
        let info = FILE_DISPOSITION_INFO { DeleteFile: true };
        // SAFETY: delete only the verified handle, never reopen by name.
        check(unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&raw const info).cast(),
                size_of_val(&info) as u32,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "creates a temporary VHDX without attaching it"]
    fn private_disk_is_dynamic_and_rejects_replacements() {
        let tmp = tempfile::tempdir().unwrap();
        let name = path(tmp.path(), "871933f7-0d78-45a9-8ea3-001123456789").unwrap();
        let disk = Disk::reserve().unwrap().create(&name).unwrap();
        assert!(name.metadata().unwrap().len() < crate::domain::vm::SCRATCH_BYTES);
        assert!(Disk::reserve().unwrap().create(&name).is_err());
        let old = tmp.path().join("saved.vhdx");
        std::fs::rename(&name, &old).unwrap();
        std::fs::write(&name, b"keep").unwrap();
        assert!(disk.pin(&name, true).is_err());
        Disk::delete(disk.pin(&old, true).unwrap()).unwrap();
        assert!(!old.exists());
        assert_eq!(std::fs::read(name).unwrap(), b"keep");
    }
}

#[test]
fn holding_a_boot_pin_blocks_rename() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("plain");
    let saved = tmp.path().join("saved");
    std::fs::write(&file, b"test").unwrap();
    let (_, disk) = Disk::open(&file, 0).unwrap();
    let pin = disk.pin(&file, false).unwrap();
    assert!(std::fs::rename(&file, &saved).is_err());
    drop(pin);
    std::fs::rename(&file, &saved).unwrap();
}
