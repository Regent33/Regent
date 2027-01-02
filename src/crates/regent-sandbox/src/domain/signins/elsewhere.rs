//! Sign-ins that lie outside of the home folder, on Linux.

use std::path::{Path, PathBuf};

/// Under Linux for Windows, a Windows home is open as well. `AppData` whole:
/// nothing in it is of use to a Linux program.
const WINDOWS_HOME: &[&str] = &[
    ".ssh",
    ".aws",
    ".azure",
    ".gnupg",
    ".kube",
    ".docker",
    ".config",
    ".cloudflared",
    ".npmrc",
    ".pypirc",
    "_netrc",
    ".git-credentials",
    ".cargo/credentials.toml",
    ".claude/.credentials.json",
    ".codex/auth.json",
    ".gemini",
    ".bash_history",
    ".regent",
    "AppData",
];

/// What lies outside of the home: a sign-in that is gone after a restart, and
/// the homes on a Windows disk, each `drives`' `<letter>/Users/<name>`.
pub(super) fn elsewhere(drives: &Path, me: u32) -> Vec<PathBuf> {
    let folders = |dir: &Path| {
        let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
        entries.map(|e| e.path()).collect::<Vec<_>>()
    };
    let drives = folders(drives).into_iter();
    let drives = drives.filter(|d| d.file_name().is_some_and(|name| name.len() == 1));
    let people = drives.flat_map(|d| folders(&d.join("Users")));
    let theirs = people.flat_map(|who| WINDOWS_HOME.iter().map(move |place| who.join(place)));
    let podman = PathBuf::from(format!("/run/user/{me}/containers"));
    std::iter::once(podman).chain(theirs).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_home_on_a_windows_disk_is_closed_and_no_other_disk_is() {
        let dir = tempfile::tempdir().unwrap();
        for made in [
            "c/Users/me/work",
            "c/Users/Public",
            "d/games",
            "usb/Users/x",
        ] {
            std::fs::create_dir_all(dir.path().join(made)).unwrap();
        }
        let closed = elsewhere(dir.path(), 1000);
        for who in ["me", "Public"] {
            for place in [".ssh", "AppData"] {
                let path = dir.path().join("c/Users").join(who).join(place);
                assert!(closed.contains(&path), "{}", path.display());
            }
        }
        assert_eq!(closed.len(), 1 + 2 * WINDOWS_HOME.len());
        assert!(closed.contains(&"/run/user/1000/containers".into()));
    }
}
