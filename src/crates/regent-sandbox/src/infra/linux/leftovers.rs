//! What a Regent that was killed leaves: what its last commands planted, the
//! sockets of their bridges, and its sandboxes' temp folders. Each is written
//! down in `$REGENT_HOME/sandbox` while it is in use, in a file that stays
//! locked as long as its Regent lives: the kernel lets go of the lock when
//! that dies, however it dies.

use super::watch::Watch;
use crate::infra::nested::Nested;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, TryLockError};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// Kept until it is finished.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Left {
    pub watch: Watch,
    pub nested: Nested,
    /// A sandbox's temp folder.
    pub temp: Option<PathBuf>,
}

/// Somewhere below this is every temp folder that may be deleted.
const TEMP: &str = "regent-sandbox";

/// One [`Left`], written down. Dropping it says that all is done.
pub(super) struct Record {
    path: PathBuf,
    file: File,
}

impl Record {
    /// `kind` is the beginning of its name: `net` for a command, whose bridge
    /// has its socket beside it, and `temp` for a sandbox.
    pub fn write(regent_home: &Path, kind: &str, left: &Left) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let (path, file) = loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("{kind}-{}-{n}.json", std::process::id());
            let path = regent_home.join("sandbox").join(name);
            match File::create_new(&path) {
                Ok(file) => break (path, file),
                // A dead one's, who had this number.
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        };
        let record = Self { path, file };
        let written = (record.file.lock())
            .and_then(|()| Ok(serde_json::to_vec(left)?))
            .and_then(|text| (&record.file).write_all(&text));
        // On a full disk, say: what deletes something must still run.
        if let Err(e) = written {
            tracing::warn!(error = %e, "sandbox: what is going on isn't written down");
        }
        Ok(record)
    }

    /// Where the bridge's socket goes.
    #[cfg(target_os = "linux")]
    pub fn socket(&self) -> PathBuf {
        self.path.with_extension("sock")
    }

    /// The command still runs. Its files are told from the owner's later ones
    /// by this time.
    #[cfg(target_os = "linux")]
    pub fn beat(&self) {
        let _ = self.file.set_modified(SystemTime::now());
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Finishes what dead Regents left in `regent_home`; another one that lives
/// keeps its own. Returns how many things were put right. Blocking.
pub fn sweep(regent_home: &Path) -> usize {
    let entries = fs::read_dir(regent_home.join("sandbox"));
    let entries = entries.into_iter().flatten().flatten().map(|e| e.path());
    let finished = |path: &PathBuf| match path.extension().and_then(|e| e.to_str()) {
        Some("json") => finish(regent_home, path),
        // With a record beside it, that one decides. A living Regent takes the
        // first who calls there for its bridge.
        Some("sock") if path.with_extension("json").exists() => false,
        Some("sock") => is_dead(path) && fs::remove_file(path).is_ok(),
        _ => false,
    };
    entries.filter(finished).count()
}

fn finish(regent_home: &Path, path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let file = File::options().read(true).write(true).open(path);
    let (true, Ok(file)) = (name.starts_with("net-") || name.starts_with("temp-"), file) else {
        return false;
    };
    match file.try_lock() {
        // Another Regent may have finished it a moment ago.
        Ok(()) if path.exists() => {}
        Ok(()) | Err(TryLockError::WouldBlock | TryLockError::Error(_)) => return false,
    }
    let ended = file.metadata().and_then(|m| m.modified());
    let ended = ended.unwrap_or(SystemTime::UNIX_EPOCH);
    match serde_json::from_reader::<_, Left>(BufReader::new(&file)) {
        Ok(left) => {
            // Logged there; no model is waiting for the notice.
            let _ = left.watch.finish(regent_home, Some(ended));
            let _ = left.nested.put_back();
            let ours = |temp: &PathBuf| {
                let mut names = temp.iter().map(|name| name.to_string_lossy());
                names.any(|name| name.starts_with(TEMP))
            };
            if let Some(temp) = left.temp.filter(ours) {
                let _ = fs::remove_dir_all(temp);
            }
        }
        // Being written just now.
        Err(_)
            if ended
                .elapsed()
                .is_ok_and(|age| age < Duration::from_secs(60)) =>
        {
            return false;
        }
        Err(e) => tracing::warn!(path = ?path, error = %e, "sandbox: a record can't be read"),
    }
    let _ = fs::remove_file(path.with_extension("sock"));
    fs::remove_file(path).is_ok()
}

/// Nobody answers at a socket whose Regent is gone.
fn is_dead(socket: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::net::UnixStream::connect(socket)
        .is_err_and(|e| e.kind() == io::ErrorKind::ConnectionRefused);
    #[cfg(not(unix))]
    return !socket.exists();
}

#[cfg(test)]
#[path = "tests/leftovers.rs"]
mod tests;
