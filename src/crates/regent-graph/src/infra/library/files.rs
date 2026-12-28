//! Reading the Library's files, and writing several of them as one. Split from
//! `library.rs` (file-size rule).

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// The files in `folder`, in order. Links to elsewhere aren't followed.
pub(super) fn names_in(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        if let Ok(name) = entry.file_name().into_string()
            && entry.file_type()?.is_file()
            && !name.starts_with('.')
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

pub(super) fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
    }
}

/// Writes every file or none. Each is written next to its place first, so a
/// full disk is found out before anything changes; when one can't take its
/// place, those that did go back to what they were.
pub(super) fn write_all(files: &[(PathBuf, Vec<u8>)]) -> io::Result<()> {
    let beside = |path: &Path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        path.with_file_name(format!(".{name}.new"))
    };
    let mut placed: Vec<(&Path, Option<Vec<u8>>)> = Vec::new();
    let mut write = || -> io::Result<()> {
        for (path, bytes) in files {
            fs::write(beside(path), bytes)?;
        }
        for (path, _) in files {
            let before = match fs::read(path) {
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                before => Some(before?),
            };
            fs::rename(beside(path), path)?;
            placed.push((path, before));
        }
        Ok(())
    };
    let written = write();
    if written.is_err() {
        for (path, before) in placed {
            let _ = match before {
                Some(bytes) => fs::write(path, bytes),
                None => fs::remove_file(path),
            };
        }
        for (path, _) in files {
            let _ = fs::remove_file(beside(path));
        }
    }
    written
}
