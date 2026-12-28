//! The macOS and Linux half: one random master key, kept by the system's key
//! store, locks every value (AES-256-GCM, a fresh nonce each time). The key's
//! NAME is bound in, so a locked value moved to another name doesn't open.
//!
//! The store is a parameter, so the tests run on any system with one in memory.

use super::again;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom as _, SystemRandom};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

type Key = [u8; 32];

/// After the store refused, how long the next value goes without asking again:
/// a program opens all its keys in one go, and each question may be a window.
const QUIET: Duration = Duration::from_secs(30);

/// Where the master key is kept, as text (KWallet stores nothing else).
pub(super) trait KeyStore {
    /// `None` when the store works and holds no master key.
    ///
    /// # Errors
    /// When there is no store, or it is locked or refuses.
    fn read(&self) -> Result<Option<String>, String>;
    /// # Errors
    /// As [`KeyStore::read`].
    fn write(&self, key: &str) -> Result<(), String>;
}

struct Seen {
    key: Option<Key>,
    refused: Option<(Instant, String)>,
}

pub(super) struct Master<S> {
    store: S,
    seen: Mutex<Seen>,
}

impl<S: KeyStore> Master<S> {
    pub(super) const fn new(store: S) -> Self {
        Self {
            store,
            seen: Mutex::new(Seen {
                key: None,
                refused: None,
            }),
        }
    }

    /// `value` locked under `name`. The first lock makes the master key, unless
    /// `depended` says values are saved that only the missing one opens.
    pub(super) fn seal(&self, name: &str, value: &str, depended: bool) -> Result<String, String> {
        // Read again each time: a remembered key could be one the store has lost.
        let key = match self.saved()? {
            Some(key) => key,
            None if depended => return Err(missing()),
            None => self.create()?,
        };
        encrypt(&key, name, value)
            .filter(|bytes| decrypt(&key, name, bytes).as_deref() == Some(value))
            .map(|bytes| STANDARD.encode(bytes))
            .ok_or_else(|| format!("{name} could not be locked"))
    }

    pub(super) fn open(&self, name: &str, sealed: &str) -> Result<String, String> {
        let damaged = || again(name, "it is damaged, or was locked on another computer");
        let bytes = STANDARD.decode(sealed).map_err(|_| damaged())?;
        // Held while the store is asked, so threads don't each open a window.
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(plain) = seen.key.and_then(|key| decrypt(&key, name, &bytes)) {
            return Ok(plain);
        }
        if let Some((at, why)) = &seen.refused
            && at.elapsed() < QUIET
        {
            return Err(format!("{name} is locked: {why}"));
        }
        match self.saved().and_then(|key| key.ok_or_else(missing)) {
            Ok(key) => {
                *seen = Seen {
                    key: Some(key),
                    refused: None,
                };
                decrypt(&key, name, &bytes).ok_or_else(damaged)
            }
            Err(why) => {
                let said = format!("{name} is locked: {why}");
                seen.refused = Some((Instant::now(), why));
                Err(said)
            }
        }
    }

    fn saved(&self) -> Result<Option<Key>, String> {
        let Some(text) = self.store.read()? else {
            return Ok(None);
        };
        STANDARD
            .decode(text.trim())
            .ok()
            .and_then(|bytes| Key::try_from(bytes).ok())
            .map(Some)
            .ok_or_else(|| "the master key in this computer's key store is damaged".to_owned())
    }

    // ponytail: two homes locked for the first time in the same instant could
    // each make a key, and the last one saved wins. A lock file shared by all
    // homes would stop that.
    fn create(&self) -> Result<Key, String> {
        let mut key = Key::default();
        SystemRandom::new()
            .fill(&mut key)
            .map_err(|_| "this computer gave no random numbers")?;
        self.store.write(&STANDARD.encode(key))?;
        if self.saved()? == Some(key) {
            Ok(key)
        } else {
            Err("this computer's key store did not keep the master key".to_owned())
        }
    }
}

fn missing() -> String {
    "the master key that opens your saved keys is not in this computer's key store (it was \
     removed, or they were locked on another computer), and a new one can't open them. Put the \
     key store back from a backup, or remove each locked key (`regent keys rm <NAME>`), enter it \
     again (`regent keys set <NAME> --stdin`) and run `regent keys lock`"
        .to_owned()
}

fn cipher(key: &Key) -> Option<LessSafeKey> {
    Some(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).ok()?))
}

fn bound_to(name: &str) -> Aad<Vec<u8>> {
    Aad::from([b"Regent key file k1\0", name.as_bytes()].concat())
}

/// The nonce, then the locked value and its tag.
fn encrypt(key: &Key, name: &str, value: &str) -> Option<Vec<u8>> {
    let mut nonce = [0; NONCE_LEN];
    SystemRandom::new().fill(&mut nonce).ok()?;
    let mut sealed = value.as_bytes().to_vec();
    let unique = Nonce::assume_unique_for_key(nonce);
    cipher(key)?
        .seal_in_place_append_tag(unique, bound_to(name), &mut sealed)
        .ok()?;
    Some([&nonce[..], &sealed].concat())
}

fn decrypt(key: &Key, name: &str, bytes: &[u8]) -> Option<String> {
    let (nonce, sealed) = bytes.split_at_checked(NONCE_LEN)?;
    let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
    let mut sealed = sealed.to_vec();
    let plain = cipher(key)?
        .open_in_place(nonce, bound_to(name), &mut sealed)
        .ok()?;
    String::from_utf8(plain.to_vec())
        .ok()
        // One line, as a key file holds it; `open_env` can't set a NUL.
        .filter(|plain| !plain.contains(['\0', '\n', '\r']))
}

#[cfg(test)]
#[path = "master_tests.rs"]
mod tests;
