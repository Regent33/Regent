//! Unit tests for the ffmpeg/ffprobe lookup (moved from `regent-tools`' camera).
//! Both tests set `REGENT_FFMPEG`, so they hold the shared env lock for writing.

use super::*;
use std::ffi::OsStr;
use std::path::Path;

const FFMPEG: &str = if cfg!(windows) {
    "ffmpeg.exe"
} else {
    "ffmpeg"
};
const FFPROBE: &str = if cfg!(windows) {
    "ffprobe.exe"
} else {
    "ffprobe"
};

/// The `REGENT_FFMPEG` override points at a specific binary; a non-existent
/// override is ignored (so it can't mask a real ffmpeg on PATH).
#[test]
fn explicit_ffmpeg_override_is_honoured_when_it_exists() {
    let _guard = crate::infra::test_support::ENV.blocking_write();
    let before = std::env::var_os("REGENT_FFMPEG");
    let dir = tempfile::tempdir().unwrap();
    let fake = dir.path().join(FFMPEG);
    std::fs::write(&fake, b"x").unwrap();

    unsafe { std::env::set_var("REGENT_FFMPEG", &fake) };
    let resolved = resolve_ffmpeg().expect("override resolves");
    assert_eq!(Path::new(&resolved), fake);

    unsafe { std::env::set_var("REGENT_FFMPEG", "Z:\\does\\not\\exist\\ffmpeg.exe") };
    assert_ne!(
        resolve_ffmpeg().as_deref(),
        Some(OsStr::new("Z:\\does\\not\\exist\\ffmpeg.exe")),
        "a bogus override must not be returned"
    );
    crate::infra::test_support::restore_env("REGENT_FFMPEG", before);

    assert!(!install_hint().is_empty());
}

#[test]
fn ffprobe_is_found_beside_an_overridden_ffmpeg() {
    let _guard = crate::infra::test_support::ENV.blocking_write();
    let before = std::env::var_os("REGENT_FFMPEG");
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(FFMPEG), b"x").unwrap();
    std::fs::write(dir.path().join(FFPROBE), b"x").unwrap();

    unsafe { std::env::set_var("REGENT_FFMPEG", dir.path().join(FFMPEG)) };
    let probe = resolve_ffprobe().expect("ffprobe beside ffmpeg");
    crate::infra::test_support::restore_env("REGENT_FFMPEG", before);

    assert_eq!(Path::new(&probe), dir.path().join(FFPROBE));
}
