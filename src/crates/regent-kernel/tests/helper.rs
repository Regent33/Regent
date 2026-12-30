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
