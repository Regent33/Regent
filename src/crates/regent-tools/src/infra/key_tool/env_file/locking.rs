//! Serialize credential updates across Rust processes and the CLI.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const ENV_LOCK_TIMEOUT: Duration = Duration::from_secs(10);
const ENV_LOCK_RETRY: Duration = Duration::from_millis(20);
/// So many refusals in a row, about a second, are no lock on its way out.
const ENV_LOCK_GOING: u32 = 50;

/// Serialize the complete read-modify-publish transaction across Regent's
/// Rust processes and the Bun CLI. Both implementations atomically create the
/// same dotenv lock directory; atomic rename alone cannot prevent two writers
/// that read the same old snapshot from losing one another's keys.
pub(super) fn with_env_lock<T>(
    path: &Path,
    operation: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let guard = EnvLock::acquire(path)?;
    let result = operation();
    drop(guard);
    result
}

struct EnvLock {
    path: PathBuf,
}

impl EnvLock {
    fn acquire(env: &Path) -> Result<Self, String> {
        if let Some(parent) = env.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let lock = sibling_with_suffix(env, ".lock");
        let started = Instant::now();
        let mut refused = 0;
        loop {
            match std::fs::create_dir(&lock) {
                Ok(()) => return Ok(Self { path: lock }),
                // Windows' answer while the one before is being removed. For a
                // folder that nobody may write to it stays the answer.
                Err(error)
                    if cfg!(windows)
                        && error.kind() == std::io::ErrorKind::PermissionDenied
                        && refused < ENV_LOCK_GOING =>
                {
                    refused += 1;
                    std::thread::sleep(ENV_LOCK_RETRY);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    refused = 0;
                    if started.elapsed() >= ENV_LOCK_TIMEOUT {
                        return Err(format!(
                            "timed out waiting for the Regent credential lock: {}; if no Regent +                             process is saving settings, remove that empty lock directory and retry",
                            lock.display()
                        ));
                    }
                    std::thread::sleep(ENV_LOCK_RETRY);
                }
                Err(error) => {
                    return Err(format!(
                        "cannot acquire Regent credential lock {}: {error}",
                        lock.display()
                    ));
                }
            }
        }
    }
}

impl Drop for EnvLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir(&self.path);
    }
}

fn sibling_with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}
