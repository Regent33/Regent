//! Resolve a sandbox helper before passing it to the launcher.
use std::path::{Path, PathBuf};

pub(super) fn resolve(path: &Path, writable: &[PathBuf]) -> Result<PathBuf, String> {
    let resolved = path.canonicalize().map_err(|e| e.to_string())?;
    // Policy roots have already been resolved. Check both the directory
    // entry (a link can be replaced) and the file that will actually run.
    if writable
        .iter()
        .any(|root| path.starts_with(root) || resolved.starts_with(root))
    {
        return Err(format!(
            "Sandbox helper {} is in a writable folder. Install Regent and bubblewrap outside the workspace.",
            path.display()
        ));
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_must_be_outside_every_writable_root() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("work");
        std::fs::create_dir(&workspace).unwrap();
        let installed = dir.path().join("installed");
        let local = workspace.join("regent-sandbox-bridge");
        for p in [&installed, &local] {
            std::fs::write(p, b"fixture").unwrap();
        }
        let roots = [workspace.canonicalize().unwrap()];
        assert_eq!(
            resolve(&installed, &roots).unwrap(),
            installed.canonicalize().unwrap()
        );
        assert!(resolve(&local, &roots).is_err());
        assert!(resolve(&dir.path().join("missing"), &roots).is_err());
        #[cfg(unix)]
        {
            let alias = dir.path().join("alias");
            std::os::unix::fs::symlink(&local, &alias).unwrap();
            assert!(resolve(&alias, &roots).is_err());
        }
    }
}
