//! `setup_ffmpeg`: on Windows, fetch the same pinned ffmpeg build the installer
//! uses and put `ffmpeg.exe` and `ffprobe.exe` in `$REGENT_HOME/bin`, after the
//! user approves the exact URL, version and hash. Other systems get the install
//! hint. The GPL build stays a separate executable; nothing is linked in.

use super::download::{DOWNLOAD_CAP, Fetcher, Http};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::{install_hint, resolve_ffmpeg, resolve_ffprobe};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Pinned in `scripts/install.ps1`; a test holds the two equal.
pub const FFMPEG_VERSION: &str = "8.1.2";
pub const FFMPEG_SHA256: &str = "DB580001CAA24AC104C8CB856CD113A87B0A443F7BDF47D8C12B1D740584A2EC";
const ENTRIES: [&str; 2] = ["ffmpeg.exe", "ffprobe.exe"];

pub(super) fn url() -> String {
    format!(
        "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-{FFMPEG_VERSION}-essentials_build.zip"
    )
}

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "setup_ffmpeg".into(),
        description: "Install ffmpeg and ffprobe into Regent's own bin folder so render_video and \
            edit_video can run. Windows only; elsewhere it returns the install command to give \
            the user. It tells the user the exact download URL, version and SHA-256 and installs \
            only after they approve. Takes no arguments. Returns {ok, ffmpeg, ffprobe}."
            .into(),
        parameters: json!({"type": "object", "properties": {}}),
        toolset: "dev".into(),
    }
}

pub(super) struct SetupFfmpegTool {
    fetcher: Arc<dyn Fetcher>,
    installed: fn() -> bool,
    can_download: bool,
}

impl SetupFfmpegTool {
    pub(super) fn real() -> Self {
        Self {
            fetcher: Arc::new(Http { cap: DOWNLOAD_CAP }),
            installed: || resolve_ffmpeg().is_some() && resolve_ffprobe().is_some(),
            can_download: cfg!(windows),
        }
    }

    #[cfg(test)]
    pub(super) fn with(
        fetcher: Arc<dyn Fetcher>,
        installed: fn() -> bool,
        can_download: bool,
    ) -> Self {
        Self {
            fetcher,
            installed,
            can_download,
        }
    }

    async fn setup(&self, ctx: &ToolContext) -> Result<Value, String> {
        if ctx.is_untrusted() {
            return Err(
                "setup_ffmpeg installs software, so it only runs in a session the user \
                        started; ask them to run it themselves."
                    .into(),
            );
        }
        if (self.installed)() {
            return Ok(json!({"ok": true, "already_installed": true,
                "ffmpeg": resolve_ffmpeg().map(|p| p.to_string_lossy().into_owned()),
                "ffprobe": resolve_ffprobe().map(|p| p.to_string_lossy().into_owned())}));
        }
        if !self.can_download {
            return Err(format!(
                "ffmpeg and ffprobe are not both installed; {}",
                install_hint()
            ));
        }
        let bin = ctx
            .regent_home()
            .ok_or("no Regent home folder is known")?
            .join("bin");
        let url = url();
        let action = format!(
            "download ffmpeg {FFMPEG_VERSION} (about 105 MB) from {url}, check its SHA-256 is \
             {FFMPEG_SHA256}, and install ffmpeg.exe and ffprobe.exe into $REGENT_HOME/bin"
        );
        let decision = ctx
            .approval
            .request("setup_ffmpeg", &action, "developer tool")
            .await;
        if decision.denied() {
            return Err(match decision.feedback() {
                Some(why) => format!("setup_ffmpeg was denied: {why}"),
                None => "setup_ffmpeg was denied by the user; nothing was downloaded.".into(),
            });
        }
        std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
        let zip = tempfile::Builder::new()
            .prefix("regent-ffmpeg-")
            .suffix(".zip")
            .tempfile()
            .map_err(|e| e.to_string())?;
        self.fetcher.fetch(&url, zip.path()).await?;
        let got = sha256_hex(zip.path()).map_err(|e| e.to_string())?;
        if !got.eq_ignore_ascii_case(FFMPEG_SHA256) {
            return Err(format!(
                "the download's SHA-256 is {got}, not the approved {FFMPEG_SHA256}; nothing was installed."
            ));
        }
        let put = extract_missing(zip.path(), &bin)?;
        Ok(
            json!({"ok": true, "ffmpeg": bin.join(ENTRIES[0]), "ffprobe": bin.join(ENTRIES[1]),
                  "installed": put}),
        )
    }
}

pub(super) fn sha256_hex(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let (mut hash, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02X}")).collect())
}

/// Copies `ffmpeg.exe` and `ffprobe.exe` out of the zip into `bin`, leaving any
/// that are already there alone. Returns the names it wrote. No `.part` is
/// left: a stale one goes before, and a failure takes its own with it.
pub(super) fn extract_missing(zip_path: &Path, bin: &Path) -> Result<Vec<String>, String> {
    let clear = || {
        for name in ENTRIES {
            let _ = std::fs::remove_file(bin.join(format!("{name}.part")));
        }
    };
    clear();
    let done = extract(zip_path, bin);
    if done.is_err() {
        clear();
    }
    done
}

fn extract(zip_path: &Path, bin: &Path) -> Result<Vec<String>, String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| format!("the download is not a zip: {e}"))?;
    let mut written = Vec::new();
    for name in ENTRIES {
        let target: PathBuf = bin.join(name);
        if target.exists() {
            continue;
        }
        let index = (0..zip.len())
            .find(|&i| {
                zip.by_index_raw(i).is_ok_and(|e| {
                    let n = e.name().replace('\\', "/");
                    n.ends_with(&format!("/bin/{name}"))
                })
            })
            .ok_or_else(|| format!("{name} is not in the download"))?;
        let mut entry = zip.by_index(index).map_err(|e| e.to_string())?;
        let partial = bin.join(format!("{name}.part"));
        let mut out = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        std::fs::rename(&partial, &target).map_err(|e| e.to_string())?;
        written.push(name.to_owned());
    }
    Ok(written)
}

#[async_trait]
impl ToolExecutor for SetupFfmpegTool {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.setup(ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}
