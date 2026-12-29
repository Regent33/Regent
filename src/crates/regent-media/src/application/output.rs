//! Where a run writes, and how long and how many may run.
//!
//! A run writes to a name of its own beside the output and takes the real name
//! only when it has finished and passed its checks. So a failed or cancelled
//! run can remove nothing but its own file, two runs that picked the same name
//! both keep a whole file, and no half-written file ever sits at a final name.

use crate::domain::error::MediaError;
use std::future::Future;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::sync::{Semaphore, SemaphorePermit};

/// Renders and edits running at once. Each holds a browser or an encoder, and
/// both tools run without asking, so a model could otherwise start dozens.
/// Chat-platform (untrusted) sessions share one slot of their own, so a
/// stranger can never hold the owner's two.
/// ponytail: fixed counts; make them a setting if a bigger machine wants more.
static OWNER: Semaphore = Semaphore::const_new(2);
static UNTRUSTED: Semaphore = Semaphore::const_new(1);

/// No render, edit step or preview runs longer than this, whatever its length.
pub(crate) const HARD_CAP: Duration = Duration::from_secs(30 * 60);
/// How long a run waits for a slot before it gives up as busy.
pub(crate) const SLOT_WAIT: Duration = Duration::from_secs(10 * 60);

/// A render: 5 minutes plus 2 s a frame (about five times what a 4K frame
/// costs on a mid-range machine), at most [`HARD_CAP`].
pub(crate) fn render_limit(frames: u32) -> Duration {
    HARD_CAP.min(Duration::from_secs(300 + 2 * u64::from(frames)))
}

/// One ffmpeg step over `input_s` seconds of video: 5 minutes plus 30 times
/// its length, at most [`HARD_CAP`]. A slow 4K re-encode fits; a stuck one not.
/// A NaN or infinite length (a probe with no frame rate) is safe too.
pub(crate) fn step_limit(input_s: f64) -> Duration {
    let s = 300.0 + 30.0 * input_s.max(0.0);
    Duration::from_secs_f64(s.min(HARD_CAP.as_secs_f64()))
}

pub(crate) fn pool(untrusted: bool) -> &'static Semaphore {
    if untrusted { &UNTRUSTED } else { &OWNER }
}

/// Waits for a free slot (at most [`SLOT_WAIT`]); hold it for the whole run.
pub(crate) async fn slot(untrusted: bool) -> Result<SemaphorePermit<'static>, MediaError> {
    wait_for(pool(untrusted), SLOT_WAIT).await
}

pub(crate) async fn wait_for(
    slots: &'static Semaphore,
    wait: Duration,
) -> Result<SemaphorePermit<'static>, MediaError> {
    match tokio::time::timeout(wait, slots.acquire()).await {
        Ok(permit) => Ok(permit.expect("the semaphore is never closed")),
        Err(_) => Err(MediaError::Invalid(format!(
            "renders busy: every slot stayed taken for {} min; try again later",
            wait.as_secs() / 60
        ))),
    }
}

/// `work`, or an error naming `what` when it takes longer than `limit`.
/// Dropping `work` kills its child processes (they are `kill_on_drop`).
pub(crate) async fn within<T>(
    limit: Duration,
    what: &str,
    work: impl Future<Output = Result<T, MediaError>>,
) -> Result<T, MediaError> {
    match tokio::time::timeout(limit, work).await {
        Ok(done) => done,
        Err(_) => Err(MediaError::Ffmpeg(format!(
            "{what} did not finish within {} s and was stopped",
            limit.as_secs()
        ))),
    }
}

/// A run's own file (or folder) beside `out`, removed on drop unless kept.
pub(crate) struct Partial {
    out: PathBuf,
    tmp: PathBuf,
    kept: bool,
}

static NEXT: AtomicU64 = AtomicU64::new(0);

impl Partial {
    /// `name.partial-<unique>.ext` beside `out`: the extension stays last, so
    /// ffmpeg still picks the container from it.
    pub(crate) fn beside(out: &Path) -> Self {
        let unique = format!(
            "{:x}{:x}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let stem = out.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
        let name = match out.extension().and_then(|e| e.to_str()) {
            Some(ext) => format!("{stem}.partial-{unique}.{ext}"),
            None => format!("{stem}.partial-{unique}"),
        };
        Self {
            out: out.to_path_buf(),
            tmp: out.with_file_name(name),
            kept: false,
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.tmp
    }

    /// Gives the finished file its real name and returns it. A name another run
    /// took meanwhile is never replaced: this one becomes `name-2`, `name-3`...
    pub(crate) fn keep(mut self) -> Result<PathBuf, MediaError> {
        let taken =
            (1..)
                .map(|n| numbered(&self.out, n))
                .find_map(|to| match place(&self.tmp, &to) {
                    Ok(()) => Some(Ok(to)),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => None,
                    Err(e) => Some(Err(e)),
                });
        let to = taken.expect("the search has no end")?;
        self.kept = true;
        Ok(to)
    }

    /// Gives the finished file its real name, replacing what is there (a
    /// rename is atomic on both systems): for the one current copy of a file,
    /// such as a project's poster, never for an export.
    pub(crate) fn replace(mut self) -> Result<PathBuf, MediaError> {
        std::fs::rename(&self.tmp, &self.out)?;
        self.kept = true;
        Ok(self.out.clone())
    }
}

impl Drop for Partial {
    fn drop(&mut self) {
        if self.kept {
            return;
        }
        let _ = std::fs::remove_file(&self.tmp);
        let _ = std::fs::remove_dir_all(&self.tmp);
        if self.tmp.exists() {
            // A just-killed encoder can hold the file a moment longer on
            // Windows (lead review m2): retry off the async worker.
            let tmp = self.tmp.clone();
            std::thread::spawn(move || crate::infra::process::remove_soon(&tmp));
        }
    }
}

/// `out` for 1, then `stem-2.ext`, `stem-3.ext`...
fn numbered(out: &Path, n: u32) -> PathBuf {
    if n == 1 {
        return out.to_path_buf();
    }
    let stem = out.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
    match out.extension().and_then(|e| e.to_str()) {
        Some(ext) => out.with_file_name(format!("{stem}-{n}.{ext}")),
        None => out.with_file_name(format!("{stem}-{n}")),
    }
}

/// Moves `from` to `to` without ever replacing what is at `to`. A hard link
/// fails when the name exists, which a rename does not (on Windows a rename
/// replaces). A folder, or a disk without hard links, falls back to a checked
/// rename.
fn place(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_file() {
        match std::fs::hard_link(from, to) {
            Ok(()) => return std::fs::remove_file(from),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(e),
            Err(_) => {}
        }
    }
    if to.exists() {
        return Err(ErrorKind::AlreadyExists.into());
    }
    std::fs::rename(from, to)
}

#[cfg(test)]
#[path = "tests/output.rs"]
mod tests;
