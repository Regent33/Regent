//! The one downloader the setup tools share (`setup_ffmpeg`, `setup_matting`,
//! `setup_sounds`): stream a file to disk, with a
//! stall limit and a size cap. A failed download leaves nothing behind.

use async_trait::async_trait;
use std::path::Path;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const STALL: Duration = Duration::from_secs(60);
/// The pinned ffmpeg zip is about 105 MB; anything far past that is not it.
pub(super) const DOWNLOAD_CAP: u64 = 150 * 1024 * 1024;

/// Where the zip comes from. A fake in tests: nothing here touches the network.
#[async_trait]
pub(crate) trait Fetcher: Send + Sync {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<(), String>;
}

pub(crate) struct Http {
    pub(crate) cap: u64,
}

#[async_trait]
impl Fetcher for Http {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<(), String> {
        let done = self.download(url, dest).await;
        if done.is_err() {
            let _ = tokio::fs::remove_file(dest).await;
        }
        done
    }
}

impl Http {
    async fn download(&self, url: &str, dest: &Path) -> Result<(), String> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client.get(url).send().await;
        let resp = resp.map_err(|e| format!("download failed: {e}"))?;
        stream_to(resp, dest, self.cap).await
    }
}

/// Streams an answer into `dest`, `cap` bytes at most. The caller clears up
/// after a failure.
pub(crate) async fn stream_to(
    mut resp: reqwest::Response,
    dest: &Path,
    cap: u64,
) -> Result<(), String> {
    if !resp.status().is_success() {
        return Err(format!("download failed: HTTP {}", resp.status()));
    }
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| e.to_string())?;
    // Give up when the stream stalls, not when a slow link is merely slow.
    let mut got = 0u64;
    while let Some(chunk) = tokio::time::timeout(STALL, resp.chunk())
        .await
        .map_err(|_| "download stalled for 60 seconds".to_owned())?
        .map_err(|e| format!("download failed: {}", e.without_url()))?
    {
        got += chunk.len() as u64;
        if got > cap {
            return Err(format!(
                "the download went past its {} MB cap and was stopped",
                cap >> 20
            ));
        }
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
    }
    file.flush().await.map_err(|e| e.to_string())
}
