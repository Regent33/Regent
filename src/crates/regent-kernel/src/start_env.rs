//! What a program was started with lies in its memory, and the system reads it
//! there for every other program of the same person: `/proc/<id>/environ` on
//! Linux, `kern.procargs2` on a Mac. The App and the terminal start the engine with
//! the keys of `.env` in its variables, and no rule of the macOS sandbox keeps a
//! command from asking (tried on a Mac, 2027-01-02). So the engine takes them out
//! of there.

use std::ffi::{CStr, c_char};

unsafe extern "C" {
    #[cfg(target_os = "macos")]
    fn _NSGetEnviron() -> *mut *mut *mut c_char;
    #[cfg(not(target_os = "macos"))]
    static environ: *mut *mut c_char;
}

/// Moves this program's variables to where nobody else can look, and blanks the
/// place they were handed over in. Everything still finds them.
pub(crate) fn out_of_sight() {
    // SAFETY: called before there is a second thread or a changed variable, so
    // `environ` is the list the system made: pointers to texts of this program's,
    // each ended by a NUL, and a null at the end. Each gets a copy that is never
    // freed, as `getenv` expects, before its old text is blanked.
    unsafe {
        #[cfg(target_os = "macos")]
        let mut at = *_NSGetEnviron();
        #[cfg(not(target_os = "macos"))]
        let mut at = environ;
        while !at.is_null() && !(*at).is_null() {
            let old = *at;
            let text = CStr::from_ptr(old).to_owned();
            let length = text.as_bytes().len();
            *at = text.into_raw();
            for n in 0..length {
                old.add(n).write_volatile(0);
            }
            at = at.add(1);
        }
    }
}
