//! Who may sign Regent Setup: only the keys built into this App. GitHub signs
//! the checksum file (`scripts/release/sign.sh`), so a Setup that somebody
//! swapped on the release page is refused, checksum and all.

use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;

const SIGNERS: &str = include_str!("../../../../../shared/contracts/releaseSigners.json");

/// The keys, or `None` when the list can't be read: then nothing is trusted.
/// Empty until the owner has made the first one: then nothing can be checked.
pub(super) fn signers() -> Option<Vec<VerifyingKey>> {
    read(SIGNERS)
}

fn read(list: &str) -> Option<Vec<VerifyingKey>> {
    let list: Vec<Value> = serde_json::from_str(list).ok()?;
    let key = |signer: &Value| VerifyingKey::from_bytes(&bytes(signer["public"].as_str()?)?).ok();
    list.iter().map(key).collect()
}

/// Whether one of these keys signed exactly this. `signature` is 128 hex
/// digits, and maybe a line end.
pub(super) fn signed(text: &[u8], signature: &[u8], by: &[VerifyingKey]) -> bool {
    let hex = std::str::from_utf8(signature).unwrap_or_default().trim();
    let Some(signature) = bytes(hex).map(|raw| Signature::from_bytes(&raw)) else {
        return false;
    };
    by.iter()
        .any(|key| key.verify_strict(text, &signature).is_ok())
}

fn bytes<const N: usize>(hex: &str) -> Option<[u8; N]> {
    let digits = hex.as_bytes();
    if digits.len() != 2 * N || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut out = [0; N];
    for (byte, pair) in out.iter_mut().zip(digits.chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
#[path = "tests/signature.rs"]
mod tests;
