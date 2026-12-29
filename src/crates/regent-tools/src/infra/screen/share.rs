//! The Butler "Share screen" marker: `$REGENT_HOME/voice/screen-share.on`,
//! which the App touches every few seconds while sharing is on.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// A marker older than this means sharing is off.
const SHARE_FRESH: Duration = Duration::from_secs(10);

/// Where the marker lives; `None` without `REGENT_HOME`.
#[must_use]
pub fn share_marker() -> Option<PathBuf> {
    std::env::var_os("REGENT_HOME")
        .map(|home| PathBuf::from(home).join("voice").join("screen-share.on"))
}

/// Whether the owner is sharing their screen right now.
#[must_use]
pub fn screen_shared(marker: &Path) -> bool {
    std::fs::metadata(marker)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < SHARE_FRESH)
}

#[cfg(test)]
#[path = "tests/share.rs"]
mod tests;
