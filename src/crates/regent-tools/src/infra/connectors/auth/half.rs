//! The second half of what the key store keeps. Every program that runs as this
//! user can read Windows' key store, a command of the agent's in the sandbox too
//! (attacked on 2026-12-28). It can't read Regent's own folder, so what is saved
//! is locked with a key that lies there: neither half opens anything alone.

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom as _, SystemRandom};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What a locked value starts with. What was saved before is JSON.
const MARK: &[u8] = b"R1";

pub(super) struct Half {
    path: PathBuf,
    id: String,
}

impl Half {
    pub(super) fn of(dir: &Path, id: &str) -> Self {
        Self {
            path: dir.join(format!("{id}.key")),
            id: id.to_owned(),
        }
    }

    fn cipher(&self) -> Option<LessSafeKey> {
        let key = std::fs::read(&self.path).ok()?;
        Some(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key).ok()?))
    }

    /// From now on only what is locked with this key counts.
    pub(super) fn begin(&self) {
        if !self.path.exists() {
            let _ = self.create();
        }
    }

    fn create(&self) -> Option<LessSafeKey> {
        let mut key = [0; 32];
        SystemRandom::new().fill(&mut key).ok()?;
        let mut file = std::fs::OpenOptions::new();
        file.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut file, 0o600);
        file.open(&self.path).ok()?.write_all(&key).ok()?;
        self.cipher()
    }

    pub(super) fn lock(&self, plain: &[u8]) -> Option<Vec<u8>> {
        let cipher = self.cipher().or_else(|| self.create())?;
        let mut nonce = [0; NONCE_LEN];
        SystemRandom::new().fill(&mut nonce).ok()?;
        let mut sealed = plain.to_vec();
        let once = Nonce::assume_unique_for_key(nonce);
        let bound = Aad::from(self.id.as_bytes());
        cipher
            .seal_in_place_append_tag(once, bound, &mut sealed)
            .ok()?;
        Some([MARK, &nonce, &sealed].concat())
    }

    /// `None`: this key doesn't open it. One from before there were two halves
    /// is taken as it is, but only while there is no key: later, somebody else
    /// put it there.
    pub(super) fn open(&self, kept: &[u8]) -> Option<Vec<u8>> {
        let Some(rest) = kept.strip_prefix(MARK) else {
            return (!self.path.exists()).then(|| kept.to_vec());
        };
        let (nonce, sealed) = rest.split_at_checked(NONCE_LEN)?;
        let once = Nonce::try_assume_unique_for_key(nonce).ok()?;
        let mut sealed = sealed.to_vec();
        let bound = Aad::from(self.id.as_bytes());
        let plain = self.cipher()?.open_in_place(once, bound, &mut sealed);
        plain.ok().map(|plain| plain.to_vec())
    }

    /// What was saved with it opens for nobody any more.
    pub(super) fn throw_away(&self) {
        let _ = std::fs::remove_file(&self.path);
    }

    /// Changes when a new key is made: a sign-in, or a sign-out.
    pub(super) fn made(&self) -> Option<SystemTime> {
        self.path.metadata().ok()?.modified().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_half_opens_anything_alone() {
        let dir = tempfile::tempdir().unwrap();
        let half = Half::of(dir.path(), "a");
        // Saved before there were two halves.
        assert_eq!(half.open(b"{}").unwrap(), b"{}");
        let kept = half.lock(b"made-up token").unwrap();
        assert!(!kept.windows(5).any(|w| w == b"token"));
        assert_eq!(half.open(&kept).unwrap(), b"made-up token");
        assert!(half.open(b"{}").is_none(), "somebody else put it there");
        assert!(half.open(&kept[..9]).is_none(), "cut off");
        let mut other = kept.clone();
        *other.last_mut().unwrap() ^= 1;
        assert!(half.open(&other).is_none(), "changed");
        std::fs::copy(dir.path().join("a.key"), dir.path().join("b.key")).unwrap();
        let elsewhere = Half::of(dir.path(), "b");
        assert!(elsewhere.open(&kept).is_none(), "another entry's");
        half.throw_away();
        assert!(half.open(&kept).is_none(), "signed out");
        assert!(half.made().is_none());
    }
}
