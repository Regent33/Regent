//! Per-profile OS credential storage. Split large OAuth grants below the Windows
//! Generic Credential size limit. Publish a new generation only after all parts exist.
use super::half::Half;
use keyring_core::{CredentialStore, Entry};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::{fs::File, path::Path, time::Duration, time::SystemTime};
use uuid::Uuid;

const VAULT: &str = "Could not access the system credential store. Unlock it and try again.";
const PART: usize = 2048;
const LIMIT: usize = 32;
// Keep the native store local to this vault. Never fall back to a file or mock.
fn native_store() -> Result<Arc<CredentialStore>, String> {
    #[cfg(target_os = "macos")]
    use apple_native_keyring_store::keychain::Store;
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    use dbus_secret_service_keyring_store::Store;
    #[cfg(windows)]
    use windows_native_keyring_store::Store;

    #[cfg(any(windows, all(unix, not(any(target_os = "ios", target_os = "android")))))]
    {
        Ok(Store::new().map_err(|_| VAULT)?)
    }
    #[cfg(not(any(windows, all(unix, not(any(target_os = "ios", target_os = "android"))))))]
    {
        Err(VAULT.into())
    }
}

pub struct Vault {
    store: Arc<CredentialStore>,
    id: String,
    half: Half,
    _lock: File,
}

fn identity(home: &Path, name: &str, url: &str, slot: &str) -> String {
    let mut digest = Sha256::new();
    // `D:/x` and `D:\\x` are one folder: a sign-in in one was not found by a
    // program that spelled it the other way.
    let home: std::path::PathBuf = home.components().collect();
    for part in [
        home.as_os_str().as_encoded_bytes(),
        name.as_bytes(),
        url.as_bytes(),
        slot.as_bytes(),
    ] {
        digest.update(part.len().to_be_bytes());
        digest.update(part);
    }
    digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Vault {
    pub async fn open(home: &Path, name: &str, url: &str, slot: &str) -> Result<Self, String> {
        let id = identity(home, name, url, slot);
        let dir = home.join("mcp-cache");
        std::fs::create_dir_all(&dir).map_err(|_| VAULT)?;
        let place = dir.join(format!("{id}.lock"));
        let first = !place.exists();
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(place)
            .map_err(|_| VAULT)?;
        for _ in 0..100 {
            if file.try_lock().is_ok() {
                let vault = Self {
                    store: native_store()?,
                    half: Half::of(&dir, &id),
                    id,
                    _lock: file,
                };
                // Any program of theirs can write into the key store. One that
                // got there before the first sign-in did not sign in (blind
                // audit 2026-12-28).
                if first || vault.current()?.is_none() {
                    vault.half.begin();
                }
                return Ok(vault);
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Err("Another process is refreshing this connector. Retry shortly.".into())
    }
    fn entry(&self, suffix: &str) -> Result<Entry, String> {
        Entry::new_in_store(&self.store, "Regent.MCP", &format!("{}{suffix}", self.id))
            .map_err(|_| VAULT.into())
    }
    fn current(&self) -> Result<Option<(Uuid, usize)>, String> {
        let bytes = match self.entry("")?.get_secret() {
            Ok(v) => v,
            Err(keyring_core::Error::NoEntry) => return Ok(None),
            Err(_) => return Err(VAULT.into()),
        };
        // Not one of ours: as good as none, so that signing in and out work.
        let ours = serde_json::from_slice::<(String, usize)>(&bytes).ok();
        let ours = ours.and_then(|(id, count)| Some((Uuid::parse_str(&id).ok()?, count)));
        Ok(ours.filter(|(_, count)| (1..=LIMIT).contains(count)))
    }
    fn erase(&self, id: Uuid, count: usize) -> Result<(), String> {
        let mut failed = false;
        for i in 0..count {
            match self.entry(&format!(".{id}.{i}"))?.delete_credential() {
                Ok(()) | Err(keyring_core::Error::NoEntry) => (),
                Err(_) => failed = true,
            }
        }
        if failed {
            return Err(VAULT.into());
        }
        Ok(())
    }
    pub fn clear(&self) -> Result<(), String> {
        if let Some((id, count)) = self.current()? {
            self.erase(id, count)?;
        }
        match self.entry("")?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => (),
            Err(_) => return Err(VAULT.into()),
        }
        self.end();
        self.half.begin();
        Ok(())
    }
    /// When the last sign-in or sign-out was, without waiting for the lock: a
    /// token from before it is no longer good.
    #[must_use]
    pub fn changed(home: &Path, name: &str, url: &str, slot: &str) -> Option<SystemTime> {
        Half::of(&home.join("mcp-cache"), &identity(home, name, url, slot)).made()
    }
    /// What is saved now opens for nobody any more, here or in another program.
    pub fn end(&self) {
        self.half.throw_away();
    }
    pub fn load(&self) -> Result<Vec<u8>, String> {
        let saved = self.read()?;
        saved.ok_or_else(|| "Sign in to this connector again.".into())
    }
    /// `None`: nothing is saved, or not by this Regent.
    pub fn read(&self) -> Result<Option<Vec<u8>>, String> {
        let Some((id, count)) = self.current()? else {
            return Ok(None);
        };
        let mut kept = Vec::new();
        for i in 0..count {
            match self.entry(&format!(".{id}.{i}"))?.get_secret() {
                Ok(part) => kept.extend(part),
                Err(keyring_core::Error::NoEntry) => return Ok(None),
                Err(_) => return Err(VAULT.into()),
            }
        }
        let Some(data) = self.half.open(&kept) else {
            tracing::warn!("a saved sign-in doesn't open with this Regent's key");
            return Ok(None);
        };
        // From before there were two halves.
        if data == kept
            && let Err(why) = self.save(&data)
        {
            tracing::warn!(why, "a saved sign-in couldn't be locked");
        }
        Ok(Some(data))
    }
    pub fn save(&self, data: &[u8]) -> Result<(), String> {
        let data = &self.half.lock(data).ok_or(VAULT)?;
        if data.is_empty() || data.len() > PART * LIMIT {
            return Err("Unsupported credential size.".into());
        }
        let previous = self.current()?;
        let id = Uuid::new_v4();
        let count = data.len().div_ceil(PART);
        let publish = || -> Result<(), String> {
            for (i, chunk) in data.chunks(PART).enumerate() {
                self.entry(&format!(".{id}.{i}"))?
                    .set_secret(chunk)
                    .map_err(|_| VAULT)?;
            }
            let index = serde_json::to_vec(&(id.to_string(), count)).map_err(|_| VAULT)?;
            self.entry("")?.set_secret(&index).map_err(|_| VAULT.into())
        };
        if let Err(e) = publish() {
            let _ = self.erase(id, count);
            return Err(e);
        }
        if let Some((old, n)) = previous {
            self.erase(old, n)?
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "vault_tests.rs"]
mod tests;
