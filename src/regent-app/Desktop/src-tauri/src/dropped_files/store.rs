//! One-use, short-lived grants populated only by native OS drop events.
use std::{
    collections::HashMap,
    fs::File,
    io::Read,
    path::PathBuf,
    time::{Duration, Instant},
};

pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;
const GRANT_LIFETIME: Duration = Duration::from_secs(300);

#[derive(Default)]
pub struct DropGrants(HashMap<PathBuf, (Instant, Result<File, String>)>);

impl DropGrants {
    pub fn record(&mut self, paths: &[PathBuf], now: Instant) {
        self.0
            .retain(|_, (issued, _)| now.duration_since(*issued) < GRANT_LIFETIME);
        for path in paths {
            // Hold the selected handle: replacing a symlink/path after the drop
            // cannot redirect a later webview request to a different file.
            let file = std::fs::metadata(path)
                .map_err(|_| "Could not inspect this file".to_string())
                .and_then(|metadata| {
                    if !metadata.is_file() {
                        return Err("Drop files, not folders".into());
                    }
                    File::open(path).map_err(|_| "Could not open this file".to_string())
                })
                .and_then(|file| {
                    let metadata = file.metadata().map_err(|_| "Could not inspect this file")?;
                    if !metadata.is_file() {
                        return Err("Drop files, not folders".into());
                    }
                    if metadata.len() > MAX_FILE_BYTES {
                        return Err("File exceeds the 20 MB limit".into());
                    }
                    Ok(file)
                });
            self.0.insert(path.clone(), (now, file));
        }
    }

    pub fn take(&mut self, path: &PathBuf, now: Instant) -> Result<File, String> {
        let (issued, file) = self
            .0
            .remove(path)
            .ok_or("File was not dropped into this window")?;
        if now.duration_since(issued) >= GRANT_LIFETIME {
            return Err("File drop expired; drop the file again".into());
        }
        file
    }
}

pub fn read_bounded(file: File) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read this file".to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("File exceeds the 20 MB limit".into());
    }
    Ok(bytes)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
