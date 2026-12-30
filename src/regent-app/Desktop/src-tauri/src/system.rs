//! The programs that come with the computer.

use std::path::PathBuf;

/// The system's own copy of `name`, by its full path: never one that PATH or
/// the folder the App stands in has first.
pub(crate) fn program(name: &str) -> PathBuf {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
        }
        let mut dir = [0u16; 260];
        // SAFETY: the buffer is ours and its length is passed with it.
        let n = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
        PathBuf::from(String::from_utf16_lossy(&dir[..n.min(dir.len())]))
            .join(name)
            .with_extension("exe")
    }
    #[cfg(not(windows))]
    PathBuf::from("/usr/bin").join(name)
}

#[test]
fn the_programs_the_app_starts_come_with_the_computer() {
    let names: &[&str] = if cfg!(windows) {
        &["curl", "taskkill", "reg"]
    } else {
        &["pkill"]
    };
    for name in names {
        let path = program(name);
        assert!(path.is_absolute() && path.is_file(), "{path:?}");
    }
}
