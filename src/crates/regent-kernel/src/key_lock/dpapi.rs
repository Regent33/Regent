//! `CryptProtectData` for the current user. Declared here, as the other small
//! Windows calls are: a feature added to `windows-sys` in the crate everything
//! depends on would rebuild the whole workspace.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[repr(C)]
struct Blob {
    len: u32,
    data: *mut u8,
}

/// Both calls take the same seven; the second one is the description, which
/// is never asked for.
type Call = unsafe extern "system" fn(
    *const Blob,
    *const c_void,
    *const Blob,
    *const c_void,
    *const c_void,
    u32,
    *mut Blob,
) -> i32;

#[link(name = "crypt32")]
unsafe extern "system" {
    fn CryptProtectData(
        input: *const Blob,
        description: *const c_void,
        entropy: *const Blob,
        reserved: *const c_void,
        prompt: *const c_void,
        flags: u32,
        output: *mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        input: *const Blob,
        description: *const c_void,
        entropy: *const Blob,
        reserved: *const c_void,
        prompt: *const c_void,
        flags: u32,
        output: *mut Blob,
    ) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
}

/// Never ask the person anything: this runs in programs with no window.
const UI_FORBIDDEN: u32 = 1;
/// Part of the format: changing it makes every locked key unreadable.
const ENTROPY: &[u8] = b"Regent key file v1";

pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    run(CryptProtectData, plain)
}

pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
    run(CryptUnprotectData, sealed)
}

fn blob(bytes: &[u8]) -> Option<Blob> {
    Some(Blob {
        len: u32::try_from(bytes.len()).ok()?,
        data: bytes.as_ptr().cast_mut(),
    })
}

fn run(call: Call, bytes: &[u8]) -> Option<Vec<u8>> {
    let (input, entropy) = (blob(bytes)?, blob(ENTROPY)?);
    let mut output = Blob {
        len: 0,
        data: null_mut(),
    };
    // SAFETY: the blobs point at slices that outlive the call, which only
    // reads them; on success Windows fills `output` with memory that is
    // copied and then freed with `LocalFree`, as documented.
    unsafe {
        let ok = call(
            &raw const input,
            null(),
            &raw const entropy,
            null(),
            null(),
            UI_FORBIDDEN,
            &raw mut output,
        );
        if ok == 0 || output.data.is_null() {
            return None;
        }
        let copy = std::slice::from_raw_parts(output.data, output.len as usize).to_vec();
        LocalFree(output.data.cast());
        Some(copy)
    }
}
