//! Nothing in the folder Regent stands in decides which program it starts, or
//! where that one runs. One test: it changes the folder and PATH for all of
//! this program.

use regent_kernel::helper::{find, folder, helper};
use std::path::{Path, PathBuf};

const NAME: &str = "regent-probe";

/// A program that says `word`, under [`NAME`] in `dir`.
fn plant(dir: &Path, word: &str) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let (file, text) = match cfg!(windows) {
        true => (format!("{NAME}.cmd"), format!("@echo {word} %CD%\r\n")),
        false => (NAME.to_owned(), format!("#!/bin/sh\necho {word} $PWD\n")),
    };
    let path = dir.join(file);
    std::fs::write(&path, text).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// Whether Windows finds a library of that name.
#[cfg(windows)]
fn loads(name: &str) -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
        fn FreeLibrary(library: isize) -> i32;
    }
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated name, and the handle it gave.
    unsafe {
        let library = LoadLibraryW(name.as_ptr());
        library != 0 && FreeLibrary(library) != 0
    }
}

#[test]
fn a_program_lying_in_the_work_folder_is_never_started() {
    let top = std::env::temp_dir().join(format!("regent-helper-{}", std::process::id()));
    let work = top.join("work");
    plant(&work, "PLANTED");
    plant(&work.join(".venv"), "PLANTED");
    let own = plant(&top.join("tools"), "own");
    std::env::set_current_dir(&work).unwrap();
    let paths = |dirs: &[&Path]| {
        let path = std::env::join_paths(dirs).unwrap();
        // SAFETY: the only test in this program, before it starts anything.
        unsafe { std::env::set_var("PATH", path) };
    };

    let (here, venv) = (Path::new("."), work.join(".venv"));
    paths(&[here, Path::new(""), Path::new(".venv"), &venv]);
    assert_eq!(find(NAME), None);
    let refused = helper(NAME).output().unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(find(here.join(NAME)), None);

    paths(&[here, &venv, &top.join("tools")]);
    assert_eq!(find(NAME).as_deref(), Some(&*own));
    let said = helper(NAME).output().unwrap().stdout;
    let said = String::from_utf8_lossy(&said).trim().to_lowercase();
    let want = format!("own {}", folder().display()).to_lowercase();
    assert_eq!(said, want);

    // A full path is taken as it is.
    assert_eq!(find(&own), Some(own));
    if cfg!(windows) {
        for name in ["cmd", "powershell", "explorer", "whoami.exe"] {
            assert!(find(name).unwrap().starts_with(folder().parent().unwrap()));
        }
    }
    #[cfg(windows)]
    {
        paths(&[&top.join("tools")]);
        let own = folder().join("version.dll");
        std::fs::copy(own, work.join("regent-probe.dll")).unwrap();
        assert!(loads("regent-probe.dll"), "the control");
        regent_kernel::helper::no_libraries_from_here();
        assert!(!loads("regent-probe.dll"));
    }
    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    std::fs::remove_dir_all(&top).unwrap();
}

/// The engine is started with the keys in its variables, and another program of
/// the same person could read them off it.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn what_it_was_started_with_is_out_of_sight() {
    const NAME: &str = "REGENT_TEST_STARTED_WITH";
    if let Ok(value) = std::env::var(NAME) {
        let before = started_with();
        assert!(before.contains(&value), "the look itself is broken");
        regent_kernel::helper::first_thing();
        assert!(!started_with().contains(&value), "still there");
        // It and what it starts have it as before.
        assert_eq!(std::env::var(NAME).as_deref(), Ok(&*value));
        let child = std::process::Command::new("/bin/sh")
            .args(["-c", &format!("printf %s \"${NAME}\"")])
            .output();
        assert_eq!(String::from_utf8_lossy(&child.unwrap().stdout), value);
        return;
    }
    let mut again = std::process::Command::new(std::env::current_exe().unwrap());
    // Alone: the other tests here would be other threads.
    again.args(["what_it_was_started_with", "--test-threads=1"]);
    assert!(
        again
            .env(NAME, "made-up-key-4711")
            .status()
            .unwrap()
            .success()
    );
}

#[cfg(target_os = "linux")]
fn started_with() -> String {
    let all = std::fs::read("/proc/self/environ").unwrap();
    String::from_utf8_lossy(&all).into_owned()
}

/// `sysctl kern.procargs2.<id>`, as any program may ask it.
#[cfg(target_os = "macos")]
fn started_with() -> String {
    use std::ffi::{c_int, c_void};
    unsafe extern "C" {
        fn sysctl(
            name: *mut c_int,
            parts: u32,
            to: *mut c_void,
            size: *mut usize,
            new: *mut c_void,
            new_size: usize,
        ) -> c_int;
    }
    let (mut name, mut all) = ([1, 49, std::process::id() as c_int], vec![0u8; 1 << 20]);
    let (mut size, none) = (all.len(), std::ptr::null_mut());
    // SAFETY: each pointer is to a live value of the size given.
    let asked = unsafe {
        sysctl(
            name.as_mut_ptr(),
            3,
            all.as_mut_ptr().cast(),
            &mut size,
            none,
            0,
        )
    };
    assert_eq!(asked, 0);
    String::from_utf8_lossy(&all[..size]).into_owned()
}
