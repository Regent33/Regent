//! Each session's own folder for temporary files: where it is, who may look in,
//! and how it goes.

use std::path::{Path, PathBuf};

/// A new folder for one session's temp files (its `TEMP` and home). On macOS the
/// path is short: a socket's has room for 103 letters, and the temp folder there
/// takes half of them. On Linux `/tmp` is everybody's, so each person has a
/// folder of their own in it.
pub(super) fn fresh(home: &Path) -> PathBuf {
    let name = uuid::Uuid::new_v4().simple().to_string();
    if cfg!(target_os = "macos") {
        return Path::new("/private/tmp").join(format!("rg-{}", &name[..8]));
    }
    let of_mine = format!("regent-sandbox{}", owner_of(home));
    std::env::temp_dir().join(of_mine).join(&name[..12])
}

#[cfg(target_os = "linux")]
fn owner_of(home: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(home).map_or_else(|_| String::new(), |home| format!("-{}", home.uid()))
}

#[cfg(not(target_os = "linux"))]
fn owner_of(_home: &Path) -> String {
    String::new()
}

/// Nobody else on this computer looks in, or has put one there before.
pub(super) fn make_private(folder: &Path) -> std::io::Result<()> {
    let mut make = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.recursive(true)
        .create(folder.parent().unwrap_or(folder))?;
    make.recursive(false).create(folder)
}

/// Go writes its packages where nothing may be deleted, and they stayed.
pub(super) fn remove(folder: &Path) {
    if std::fs::remove_dir_all(folder).is_ok() {
        return;
    }
    let mut todo = vec![folder.to_path_buf()];
    while let Some(at) = todo.pop() {
        let Ok(about) = std::fs::symlink_metadata(&at) else {
            continue;
        };
        let mut rights = about.permissions();
        #[cfg(unix)]
        std::os::unix::fs::PermissionsExt::set_mode(&mut rights, 0o700);
        // What the lint warns of is Unix, where the line above does it.
        #[cfg(not(unix))]
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        // A link's rights are those of what it leads to, and that isn't ours.
        if !about.file_type().is_symlink() {
            let _ = std::fs::set_permissions(&at, rights);
        }
        if about.is_dir() {
            let inside = std::fs::read_dir(&at).into_iter().flatten().flatten();
            todo.extend(inside.map(|entry| entry.path()));
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Go's packages lie in folders where nothing may be deleted.
    #[test]
    fn a_folder_goes_with_what_is_closed_in_it() {
        let home = tempfile::tempdir().unwrap();
        let mine = home.path().join("all").join("one");
        make_private(&mine).unwrap();
        assert!(make_private(&mine).is_err(), "somebody made it before");
        let closed = mine.join("go").join("pkg");
        std::fs::create_dir_all(&closed).unwrap();
        for path in [closed.join("a.go"), closed.clone()] {
            if path.extension().is_some() {
                std::fs::write(&path, "x").unwrap();
            }
            let mut rights = std::fs::metadata(&path).unwrap().permissions();
            rights.set_readonly(true);
            std::fs::set_permissions(&path, rights).unwrap();
        }
        remove(&mine);
        assert!(!mine.exists());
    }

    #[test]
    fn each_session_has_a_folder_of_its_own() {
        let home = std::env::temp_dir();
        assert_ne!(fresh(&home), fresh(&home));
    }
}
