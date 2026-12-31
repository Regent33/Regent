//! Where Blender is on this computer.

use regent_kernel::helper::{find, helper};
use std::path::{Path, PathBuf};

const NAME: &str = if cfg!(windows) {
    "blender.exe"
} else {
    "blender"
};

pub(super) fn blender() -> Option<PathBuf> {
    let program = |folder: PathBuf| Some(folder.join(NAME)).filter(|file| file.is_file());
    find("blender")
        .or_else(|| places().into_iter().find_map(program))
        .or_else(|| installed().into_iter().find_map(program))
}

/// Where its own installers put it, the newest first.
fn places() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        return vec![PathBuf::from("/Applications/Blender.app/Contents/MacOS")];
    }
    if !cfg!(windows) {
        return vec![PathBuf::from("/snap/bin"), PathBuf::from("/usr/bin")];
    }
    let all = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let all = all.map(|folder| folder.join("Blender Foundation"));
    let found = all.and_then(|folder| std::fs::read_dir(folder).ok());
    let mut found: Vec<_> = (found.into_iter().flatten().flatten())
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found.reverse();
    found
}

/// Windows' own list of programs, for one that was put on another drive.
fn installed() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let list = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let ask = |root: &str| {
        helper("reg")
            .args(["query", &format!(r"{root}\{list}"), "/s"])
            .args(["/v", "InstallLocation"])
            .output()
    };
    (["HKLM", "HKCU"].iter())
        .filter_map(|root| ask(root).ok())
        .flat_map(|said| folders(&String::from_utf8_lossy(&said.stdout)))
        .collect()
}

/// `    InstallLocation    REG_SZ    D:\Blender\`
fn folders(said: &str) -> Vec<PathBuf> {
    said.lines()
        .filter_map(|line| line.split_once("REG_SZ"))
        .map(|(_, folder)| Path::new(folder.trim().trim_matches('"')).to_path_buf())
        .filter(|folder| folder.is_absolute())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn windows_list_of_programs_is_read() {
        let said = "\r\nHKEY_LOCAL_MACHINE\\...\\{1}\r\n    InstallLocation    REG_SZ    \
                    D:\\Blender\\\r\n\r\nHKEY_LOCAL_MACHINE\\...\\{2}\r\n    InstallLocation    \
                    REG_SZ    \r\nEnd of search: 2 match(es) found.\r\n";
        assert_eq!(folders(said), [PathBuf::from("D:\\Blender\\")]);
    }
}
