//! Identify a never-attached VHDX after interruption, before the Windows
//! file identity could be recorded. Never open a parent disk or mount it.
use super::sys::{Handle, wide};
use super::vm_socket::guid;
use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Storage::Vhd::*;

const STORAGE: VIRTUAL_STORAGE_TYPE = VIRTUAL_STORAGE_TYPE {
    DeviceId: VIRTUAL_STORAGE_TYPE_DEVICE_VHDX,
    VendorId: VIRTUAL_STORAGE_TYPE_VENDOR_MICROSOFT,
};

fn check(code: u32) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

pub(super) fn create(path: &Path, token: &str) -> io::Result<()> {
    let params = CREATE_VIRTUAL_DISK_PARAMETERS {
        Version: CREATE_VIRTUAL_DISK_VERSION_2,
        Anonymous: CREATE_VIRTUAL_DISK_PARAMETERS_0 {
            Version2: CREATE_VIRTUAL_DISK_PARAMETERS_0_1 {
                UniqueId: guid(token)?,
                MaximumSize: crate::domain::vm::SCRATCH_BYTES,
                SectorSizeInBytes: 512,
                ..Default::default()
            },
        },
    };
    let mut storage = STORAGE;
    let name = wide(path);
    let mut handle = null_mut();
    // SAFETY: synchronous call, valid versioned input, NUL-terminated
    // file name and writable handle. No overwrite or host attachment.
    check(unsafe {
        CreateVirtualDisk(
            &raw mut storage,
            name.as_ptr(),
            VIRTUAL_DISK_ACCESS_NONE,
            null_mut(),
            CREATE_VIRTUAL_DISK_FLAG_NONE,
            0,
            &params,
            null(),
            &mut handle,
        )
    })?;
    drop(Handle(handle));
    Ok(())
}

/// Caller keeps a read handle denying rename across this lookup. The
/// random token was persisted before calling CreateVirtualDisk.
pub(super) fn verify(path: &Path, token: &str) -> io::Result<()> {
    let expected = guid(token)?;
    let mut storage = STORAGE;
    let name = wide(path);
    let mut raw = null_mut();
    let params = OPEN_VIRTUAL_DISK_PARAMETERS {
        Version: OPEN_VIRTUAL_DISK_VERSION_1,
        ..Default::default()
    };
    // Keep the storage descriptor in writable memory for the VHD provider.
    // SAFETY: valid input and handle output. Query metadata only.
    check(unsafe {
        OpenVirtualDisk(
            &raw mut storage,
            name.as_ptr(),
            VIRTUAL_DISK_ACCESS_GET_INFO,
            OPEN_VIRTUAL_DISK_FLAG_NO_PARENTS,
            &params,
            &mut raw,
        )
    })?;
    let disk = Handle(raw);
    let mut info = GET_VIRTUAL_DISK_INFO {
        Version: GET_VIRTUAL_DISK_INFO_IDENTIFIER,
        ..Default::default()
    };
    let mut size = size_of_val(&info) as u32;
    let mut used = 0;
    // SAFETY: the disk handle is live, and the buffer matches its advertised size.
    check(unsafe { GetVirtualDiskInformation(disk.0, &mut size, &mut info, &mut used) })?;
    // SAFETY: the successful identifier request initialized this union member.
    let id = unsafe { info.Anonymous.Identifier };
    if (id.data1, id.data2, id.data3, id.data4)
        != (
            expected.data1,
            expected.data2,
            expected.data3,
            expected.data4,
        )
    {
        return Err(io::Error::other("unexpected scratch disk identifier"));
    }
    Ok(())
}
