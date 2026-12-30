//! Whether the Windows tier's "no read from sandboxes" label is on a path,
//! for `sandbox.status`.
//!
//! ponytail: reads the label the way `regent-sandbox`'s private
//! `security::label_of` does; move it beside `Restricted::unlabel` there
//! once that crate's Windows files are free to edit.

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::LABEL_SECURITY_INFORMATION;

/// Whether any existing path among `paths` wears the Medium no-read-up label.
pub(super) fn any_labelled(paths: &[PathBuf]) -> bool {
    (paths.iter().filter(|p| p.exists()))
        .filter_map(|p| label_of(p))
        .any(|sddl| sddl.contains("NWNR;;;ME)"))
}

/// The path's label as SDDL; `None` when it can't be read.
fn label_of(path: &Path) -> Option<String> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut sd = null_mut();
    // SAFETY: a NUL-terminated path; only the descriptor is asked for, and
    // it is freed below.
    let err = unsafe {
        GetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            LABEL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut sd,
        )
    };
    if err != 0 {
        return None;
    }
    let (mut text, mut len) = (null_mut::<u16>(), 0u32);
    // SAFETY: `sd` is the descriptor just returned; the string is
    // LocalAlloced for us and freed below.
    let ok = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd,
            SDDL_REVISION_1,
            LABEL_SECURITY_INFORMATION,
            &mut text,
            &mut len,
        )
    };
    // SAFETY: `len` UTF-16 units at `text` when the call succeeded.
    let sddl = (ok != 0).then(|| unsafe {
        String::from_utf16_lossy(std::slice::from_raw_parts(text, len as usize))
    });
    // SAFETY: both buffers came from the calls above (null is a no-op).
    unsafe {
        LocalFree(text.cast());
        LocalFree(sd);
    }
    sddl
}
