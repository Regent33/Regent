//! Gets Regent Setup, checks it against the signed checksum published beside
//! it, and opens it. A file that is partial, too large or not the published one never
//! stays on the disk, and none is opened without a second look.

use super::{curl, release, signature, Problem};
use ed25519_dalek::VerifyingKey;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::future::Future;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::Url;

const MAX_CHECKSUM: u64 = 1024;

#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub bytes: u64,
    pub silence: Duration,
}

/// A Setup file that matched its published checksum.
#[derive(Debug)]
pub(super) struct Setup {
    pub path: PathBuf,
    pub sha256: String,
}

/// Saves the file at `address` as `dir/name`, in a `dir` made fresh for it.
/// The checksum has to be signed `by` one of these; with none of them nothing
/// is signed yet. `percent` hears each new whole percent. When it fails, or
/// `stop` comes first, the folder goes.
pub(super) async fn download(
    address: &Url,
    name: &str,
    dir: &Path,
    limits: Limits,
    by: &[VerifyingKey],
    stop: impl Future<Output = ()>,
    percent: impl Fn(u8),
) -> Result<Setup, Problem> {
    let got = tokio::select! {
        got = fetch(address, name, dir, limits, by, percent) => got,
        () = stop => Err(Problem::Cancelled),
    };
    if got.is_err() {
        let _ = std::fs::remove_dir_all(dir);
    }
    got
}

async fn fetch(
    address: &Url,
    name: &str,
    dir: &Path,
    limits: Limits,
    by: &[VerifyingKey],
    percent: impl Fn(u8),
) -> Result<Setup, Problem> {
    let sums = beside(address, ".sha256", limits).await?;
    if !by.is_empty() {
        let signature = match beside(address, ".sha256.sig", limits).await {
            Err(Problem::NoSetup) => return Err(Problem::Mismatch),
            answer => answer?,
        };
        // The name has the version in it: an older Setup can't stand in for a newer.
        if !signature::signed(&sums, &signature, by) || !release::is_about(&sums, name) {
            return Err(Problem::Mismatch);
        }
    }
    let sha256 = release::checksum(&sums).ok_or(Problem::NoSetup)?;

    fresh_folder(dir).map_err(|_| Problem::Disk)?;
    let path = dir.join(name);
    let mut file = File::create_new(&path).map_err(|_| Problem::Disk)?;
    let mut hash = Sha256::new();
    let (mut got, mut told) = (0, 0);
    curl::get(address, limits.bytes, limits.silence, |piece, whole| {
        file.write_all(piece).map_err(|_| Problem::Disk)?;
        hash.update(piece);
        got += piece.len() as u64;
        let now = whole.map_or(0, |whole| (got * 100 / whole.max(1)).min(100) as u8);
        if now > told {
            told = now;
            percent(now);
        }
        Ok(())
    })
    .await?;
    file.sync_all().map_err(|_| Problem::Disk)?;
    drop(file);
    if format!("{:x}", hash.finalize()) != sha256 {
        return Err(Problem::Mismatch);
    }
    Ok(Setup { path, sha256 })
}

/// The small file `<address><ending>`.
async fn beside(address: &Url, ending: &str, limits: Limits) -> Result<Vec<u8>, Problem> {
    let url = Url::parse(&format!("{address}{ending}")).map_err(|_| Problem::NoSetup)?;
    let mut text = Vec::new();
    curl::get(&url, MAX_CHECKSUM, limits.silence, |piece, _| {
        text.extend_from_slice(piece);
        Ok(())
    })
    .await?;
    Ok(text)
}

/// An empty folder that only this person can use.
fn fresh_folder(dir: &Path) -> std::io::Result<()> {
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if dir.exists() {
        std::fs::remove_dir_all(dir)?;
    }
    #[allow(unused_mut)]
    let mut folder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
    folder.create(dir)
}

/// Checks the file once more and hands it to `start`. On Windows the file stays
/// locked from before the check until Setup runs, so nothing can swap it.
pub(super) fn open(
    setup: &Setup,
    start: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<(), Problem> {
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 1); // FILE_SHARE_READ
    let mut file = options.open(&setup.path).map_err(|_| Problem::Mismatch)?;
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).map_err(|_| Problem::Mismatch)?;
    if format!("{:x}", hash.finalize()) != setup.sha256 {
        return Err(Problem::Mismatch);
    }
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .map_err(|_| Problem::Open)?;
    start(&setup.path).map_err(|_| Problem::Open)
}

/// Starts Setup so that it outlives this App.
pub(super) fn start(path: &Path) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut setup = Command::new(path);
    setup
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut setup, 0);
    let mut running = setup.spawn()?;
    // An AppImage without what it needs to run ends at once. Better to see
    // that here than to close Regent and leave the person with nothing.
    std::thread::sleep(Duration::from_secs(1));
    match running.try_wait()? {
        Some(ended) if !ended.success() => Err(std::io::ErrorKind::Other.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "tests/setup.rs"]
mod tests;
