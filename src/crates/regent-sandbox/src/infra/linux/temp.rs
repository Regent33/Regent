//! A folder of each person's own for the temp folders of their sandboxes.

use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::PathBuf;

/// `regent-sandbox-<uid>` in the computer's temp folder, which nobody else can
/// open. Under one name for all, it belonged to who came first, and no one
/// else's sandbox could start. Another person can take this name too, so it is
/// used only when it is ours.
pub fn temp_folder() -> io::Result<PathBuf> {
    // SAFETY: a plain syscall that can't fail.
    let me = unsafe { libc::getuid() };
    for n in 0..100 {
        let more = if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        };
        let folder = std::env::temp_dir().join(format!("regent-sandbox-{me}{more}"));
        match DirBuilder::new().mode(0o700).create(&folder) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
        let meta = fs::symlink_metadata(&folder)?;
        if meta.is_dir() && meta.uid() == me && meta.mode() & 0o077 == 0 {
            return Ok(folder);
        }
    }
    Err(io::ErrorKind::PermissionDenied.into())
}
