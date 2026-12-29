//! Path shapes that matter when handing a directory to a CHILD PROCESS, and
//! the one way Regent's own folder is made.

use std::path::{Path, PathBuf};

/// Makes `$REGENT_HOME`, for its owner alone. It holds chats, sign-ins and the
/// call token, and macOS and Linux let every account on the computer read a
/// new folder. On Windows a folder inside a person's profile is already theirs.
///
/// A home that belongs to another account (a mounted volume) can't be changed
/// by this one, and Regent still has to run there: it is left as it is.
pub fn private_home(home: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(home)?.permissions().mode();
        if mode & 0o077 != 0 {
            let owners = std::fs::Permissions::from_mode(mode & 0o700);
            let _ = std::fs::set_permissions(home, owners);
        }
    }
    Ok(())
}

/// Both ends resolve the same private camera directory. Only generated
/// session ids are safe as path components, including on Windows.
pub fn call_camera_dir(home: &Path, id: &str) -> Option<PathBuf> {
    let uuid = id.strip_prefix("sess_")?;
    (uuid.len() == 32 && uuid.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| home.join("voice").join("calls").join(id))
}

/// Windows extended-length prefix that `std::fs::canonicalize` prepends.
const EXTENDED: &str = r"\\?\";
/// The one extended form that is a genuine network path — stripping this would
/// turn `\\?\UNC\server\share` into the meaningless `UNC\server\share`.
const EXTENDED_UNC: &str = r"\\?\UNC\";

/// Whether `path` names a file on another computer, or a device:
/// `\\server\share`, `//server/share`, `\\?\UNC\…`, `\\.\pipe\…`.
///
/// Ask this before anything looks at a path that somebody else wrote: a model,
/// a page, a command's output. To look is to dial that computer with the
/// owner's Windows sign-in, whose hash it then has, and the path can carry words
/// there. Canonicalizing it to see whether it is allowed is already too late.
/// `\\?\C:\…` is a local drive.
#[must_use]
pub fn on_another_computer(path: &str) -> bool {
    let path = path.replace('/', r"\");
    // `\??\` is how Windows itself writes `\\?\`, and it is taken as it is.
    let bare = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\??\"));
    match bare.map(str::as_bytes) {
        Some(d) => !(d.len() >= 2 && d[0].is_ascii_alphabetic() && d[1] == b':'),
        None => path.starts_with(r"\\"),
    }
}

/// A path safe to use as a child process's working directory.
///
/// `std::fs::canonicalize` returns the extended-length form on Windows
/// (`\\?\D:\motivfy`). PowerShell tolerates it, but a great many real tools do
/// not: anything that shells out through CMD.EXE — `flutter`, `npm`, and every
/// other `.bat`/`.cmd` shim — prints
///
/// ```text
/// '\\?\D:\motivfy'
/// CMD.EXE was started with the above path as the current directory.
/// UNC paths are not supported.  Defaulting to Windows directory.
/// ```
///
/// …and then runs in `C:\Windows`, where the project is not. Reported 2026-07-30
/// as `flutter clean` failing with "No pubspec.yaml file found" inside a terminal
/// whose prompt showed the right folder.
///
/// Applied ONLY at the spawn boundary, deliberately. The canonical extended form
/// stays everywhere else because the sandbox jail compares candidate paths
/// against the canonical root by prefix — de-UNC-ing the stored root would make
/// every one of those comparisons fail and refuse all file access.
///
/// A no-op on Unix, and a no-op for genuine `\\?\UNC\` network paths.
#[must_use]
pub fn spawn_cwd(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if !text.starts_with(EXTENDED) || text.starts_with(EXTENDED_UNC) {
        return path.to_path_buf();
    }
    let rest = &text[EXTENDED.len()..];
    // Only a drive-letter path is safe to shorten: `D:\…`. Anything else keeps
    // the prefix rather than being guessed at.
    let looks_like_drive = {
        let bytes = rest.as_bytes();
        bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    };
    if looks_like_drive {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn regents_folder_is_its_owners_alone() {
        use std::os::unix::fs::PermissionsExt;
        let parent = std::env::temp_dir().join(format!("regent-home-{}", std::process::id()));
        let mode = |dir: &Path| std::fs::metadata(dir).unwrap().permissions().mode() & 0o777;
        let home = parent.join("new");
        private_home(&home).unwrap();
        assert_eq!(mode(&home), 0o700);
        // One from before this rule is closed too.
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_home(&home).unwrap();
        assert_eq!(mode(&home), 0o700);
        std::fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn the_extended_drive_prefix_is_removed() {
        assert_eq!(
            spawn_cwd(Path::new(r"\\?\D:\motivfy")),
            PathBuf::from(r"D:\motivfy")
        );
        assert_eq!(spawn_cwd(Path::new(r"\\?\C:\")), PathBuf::from(r"C:\"));
    }

    /// `\\?\UNC\server\share` really is a network path; stripping the prefix
    /// yields `UNC\server\share`, which resolves to nothing.
    #[test]
    fn a_genuine_network_path_is_left_alone() {
        let unc = Path::new(r"\\?\UNC\server\share\proj");
        assert_eq!(spawn_cwd(unc), unc.to_path_buf());
    }

    #[test]
    fn ordinary_paths_pass_through_untouched() {
        for p in [
            r"D:\motivfy",
            "/home/ada/proj",
            r"\\server\share",
            "relative/dir",
        ] {
            assert_eq!(spawn_cwd(Path::new(p)), PathBuf::from(p), "{p}");
        }
    }

    /// An extended prefix on something that is not a drive path is left as-is
    /// rather than mangled into a guess.
    #[test]
    fn an_unrecognised_extended_form_keeps_its_prefix() {
        let odd = Path::new(r"\\?\Volume{1234}\data");
        assert_eq!(spawn_cwd(odd), odd.to_path_buf());
    }

    #[test]
    fn a_path_on_another_computer_is_told_from_a_local_one() {
        for theirs in [
            r"\\server\share\x.png",
            "//server/share/x.png",
            r"\/server\share",
            r"\\?\UNC\server\share\x.png",
            r"\\.\pipe\x",
            r"\\server@8080\DavWWWRoot\x",
            r"\??\UNC\server\share\x",
        ] {
            assert!(on_another_computer(theirs), "{theirs}");
        }
        for ours in [
            r"C:\x",
            r"\\?\C:\x",
            r"\??\C:\x",
            "/home/me",
            r"\x",
            "a//b",
            "",
            "x.png",
        ] {
            assert!(!on_another_computer(ours), "{ours}");
        }
    }
}
