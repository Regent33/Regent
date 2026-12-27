//! What this machine's ffmpeg can encode, asked once.

use crate::domain::error::MediaError;
use crate::domain::export::parse_encoders;
use crate::infra::ffmpeg_path::{install_hint, resolve_ffmpeg};
use std::collections::BTreeSet;
use std::ffi::OsString;
use tokio::sync::OnceCell;

static ENCODERS: OnceCell<BTreeSet<String>> = OnceCell::const_new();

/// The ffmpeg to use, or an error that says how to get one.
pub fn ffmpeg() -> Result<OsString, MediaError> {
    resolve_ffmpeg().ok_or_else(|| {
        MediaError::Ffmpeg(format!(
            "ffmpeg was not found; {} (the setup_ffmpeg tool can fetch it on Windows)",
            install_hint()
        ))
    })
}

/// Encoder names from `ffmpeg -hide_banner -encoders`, cached for the process.
pub async fn encoders() -> Result<&'static BTreeSet<String>, MediaError> {
    ENCODERS
        .get_or_try_init(|| async {
            let mut cmd = tokio::process::Command::new(ffmpeg()?);
            cmd.args(["-hide_banner", "-encoders"]).kill_on_drop(true);
            super::process::prepare(&mut cmd);
            let out = cmd
                .output()
                .await
                .map_err(|e| MediaError::Ffmpeg(format!("cannot run ffmpeg: {e}")))?;
            Ok(parse_encoders(&String::from_utf8_lossy(&out.stdout)))
        })
        .await
}
