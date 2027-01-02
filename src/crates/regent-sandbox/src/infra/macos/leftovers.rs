//! What a sandbox leaves behind when Regent is killed: programs in a session of
//! their own, and its temp folder. Each sandbox has a note in
//! `$REGENT_HOME/sandbox/running`, named by its mark, that says where its temp
//! folder is. Regent holds the note's lock for as long as it lives, so the
//! sandbox of a note that can be locked is nobody's any more.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MARK: &str = "regent.sandbox.";

fn notes(regent_home: &Path) -> PathBuf {
    regent_home.join("sandbox").join("running")
}

/// One sandbox's temp folder and its note. Dropped, both go: drop it when the
/// sandbox's programs have ended.
pub(super) struct Running {
    /// A name that no other sandbox ever has.
    pub mark: String,
    temp: PathBuf,
    /// The note, with its lock. `None` when it couldn't be written: then a
    /// killed Regent leaves its temp folder behind.
    note: Option<(PathBuf, File)>,
}

impl Running {
    /// Makes the temp folder if it isn't there.
    pub fn begin(regent_home: &Path, temp: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let (now, n) = (
            now.map_or(0, |d| d.as_nanos()),
            NEXT.fetch_add(1, Ordering::Relaxed),
        );
        let mark = format!("{MARK}{}.{now}.{n}", std::process::id());
        fs::create_dir_all(temp)?;
        let note = note(&notes(regent_home), &mark, temp);
        if let Err(error) = &note {
            tracing::warn!(%error, "sandbox: no note of it could be left");
        }
        Ok(Self {
            mark,
            temp: temp.to_path_buf(),
            note: note.ok(),
        })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        remove(&self.temp);
        if let Some((path, _lock)) = self.note.take() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Locked before it gets its name: without a lock it would be swept.
fn note(notes: &Path, mark: &str, temp: &Path) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(notes)?;
    let (unnamed, path) = (notes.join(format!(".{mark}")), notes.join(mark));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&unnamed)?;
    file.try_lock().map_err(io::Error::from)?;
    file.write_all(temp.to_string_lossy().as_bytes())?;
    fs::rename(&unnamed, &path)?;
    Ok((path, file))
}

/// Clears up after every Regent on this home that no longer lives: `end` ends
/// the programs in the sandbox with a mark, then its temp folder goes. Says how
/// many there were.
pub(super) fn sweep(regent_home: &Path, end: impl Fn(&str)) -> usize {
    let mut swept = 0;
    for entry in fs::read_dir(notes(regent_home))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name();
        let Some(mark) = name.to_str().filter(|name| name.starts_with(MARK)) else {
            continue;
        };
        let Ok(mut note) = File::open(entry.path()) else {
            continue;
        };
        let mut temp = String::new();
        if note.try_lock().is_err() || note.read_to_string(&mut temp).is_err() {
            continue; // A living Regent's.
        }
        end(mark);
        remove(Path::new(&temp));
        let _ = fs::remove_file(entry.path());
        swept += 1;
    }
    swept
}

/// Removes the temp folder `dir`, and what a command made read-only in it, such
/// as Go's module cache.
fn remove(dir: &Path) {
    if dir.is_absolute() && fs::remove_dir_all(dir).is_err() {
        make_writable(dir);
        if let Err(error) = fs::remove_dir_all(dir)
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(%error, "sandbox: a temp folder is still there");
        }
    }
}

/// `dir` and the folders in it. Never through a link: that leads elsewhere.
fn make_writable(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            make_writable(&entry.path());
        }
    }
}

#[cfg(test)]
#[path = "tests/leftovers.rs"]
mod tests;
