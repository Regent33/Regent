//! Sandbox critic r2 I5: the command's environment broke Rust and Python.
//! rustup found no toolchain (the home is the turn temp), and Python's
//! install manager failed without `LOCALAPPDATA`.

use super::tests::{env_with, get};
use std::path::Path;

/// The Windows folders a command is given: paths, never secrets (what is
/// read under them is still decided by the labels).
const FOLDERS: &[(&str, &str)] = &[
    ("LOCALAPPDATA", r"C:\Users\me\AppData\Local"),
    ("ProgramData", r"C:\ProgramData"),
    ("ProgramFiles", r"C:\Program Files"),
    ("ProgramFiles(x86)", r"C:\Program Files (x86)"),
    ("ProgramW6432", r"C:\Program Files"),
    ("CommonProgramFiles", r"C:\Program Files\Common Files"),
    (
        "CommonProgramFiles(x86)",
        r"C:\Program Files (x86)\Common Files",
    ),
    ("CommonProgramW6432", r"C:\Program Files\Common Files"),
    ("SystemDrive", "C:"),
    ("ALLUSERSPROFILE", r"C:\ProgramData"),
    ("PUBLIC", r"C:\Users\Public"),
];

#[test]
fn the_system_folders_reach_the_command_and_the_home_stays_the_turn_temp() {
    let mut base = FOLDERS.to_vec();
    base.push(("USERPROFILE", r"C:\Users\me"));
    base.push(("APPDATA", r"C:\Users\me\AppData\Roaming"));
    let env = env_with(&base, |_| false);
    for (name, value) in FOLDERS {
        assert_eq!(get(&env, name), [*value], "{name}");
    }
    assert_eq!(get(&env, "USERPROFILE"), [r"C:\t\turn"]);
    assert_eq!(get(&env, "HOME"), [r"C:\t\turn"]);
    // `next build` keeps its settings there, and stopped at the owner's.
    let settings = Path::new(r"C:\t\turn").join(r"AppData\Roaming");
    assert_eq!(get(&env, "APPDATA"), [settings.to_str().unwrap()]);
}

#[test]
fn rustup_home_is_the_callers_or_the_profiles_when_it_exists() {
    let profile = [("USERPROFILE", r"C:\Users\me")];
    let default = Path::new(r"C:\Users\me").join(".rustup");
    let env = env_with(&profile, |p| p == default);
    assert_eq!(get(&env, "RUSTUP_HOME"), [default.to_str().unwrap()]);
    let env = env_with(&profile, |_| false);
    assert!(get(&env, "RUSTUP_HOME").is_empty(), "{env:?}");
    let set = [
        ("RUSTUP_HOME", r"D:\rustup"),
        ("USERPROFILE", r"C:\Users\me"),
    ];
    assert_eq!(
        get(&env_with(&set, |p| p == default), "RUSTUP_HOME"),
        [r"D:\rustup"]
    );
}

/// Each tool's cache is the workspace's (`tool_cache`), whatever the caller
/// set: the owner's `~/.cargo` and caches stay unwritable.
#[test]
fn each_tool_writes_to_the_workspaces_cache() {
    let base = [
        ("CARGO_HOME", r"C:\Users\me\.cargo"),
        ("PIP_CACHE_DIR", r"C:\Users\me\pip"),
        ("NPM_CONFIG_CACHE", r"C:\Users\me\npm"),
    ];
    let env = env_with(&base, |_| false);
    assert_eq!(
        get(&env, "CARGO_HOME"),
        [Path::new(r"C:\cache").join("cargo").to_str().unwrap()]
    );
    assert_eq!(
        get(&env, "PIP_CACHE_DIR"),
        [Path::new(r"C:\cache").join("pip").to_str().unwrap()]
    );
    for (name, folder) in [
        ("npm_config_cache", "npm"),
        ("GOCACHE", "go"),
        ("UV_CACHE_DIR", "uv"),
    ] {
        let cache = Path::new(r"C:\cache").join(folder);
        assert_eq!(get(&env, name), [cache.to_str().unwrap()], "{name}");
    }
}

/// The owner's own modules are still found, behind what Python reads first.
#[test]
fn python_looks_into_the_cache_first() {
    let first = Path::new(r"C:\cache").join("python").display().to_string();
    let env = env_with(&[], |_| false);
    assert_eq!(get(&env, "PYTHONPATH"), [first.as_str()]);
    let env = env_with(&[("PythonPath", r"D:\mine")], |_| false);
    assert_eq!(get(&env, "PYTHONPATH"), [format!(r"{first};D:\mine")]);
}
