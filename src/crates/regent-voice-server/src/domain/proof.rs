//! How the voice server shows that it is Regent's own. A program in the sandbox
//! can hold the port and answer `/health` like it (blind audit 2026-12-28), but
//! it can't read the call token's file, so it can't give this answer. The App
//! and `regent voice live test` ask for it before they send the token or any sound.

use sha2::{Digest, Sha256};

/// The answer to `nonce`, asked at `address` (`127.0.0.1:8000`). The address is
/// in it so that nobody passes on what the real one says at another port. The
/// token is last: with it first, an answer could be made longer without it.
#[must_use]
pub fn proof(address: &str, nonce: &str, token: &str) -> String {
    let sum = Sha256::digest(format!("regent-voice-server {address} {nonce} {token}"));
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether `nonce` is one: 32 hex digits, new for every question.
#[must_use]
pub fn is_nonce(nonce: &str) -> bool {
    nonce.len() == 32 && nonce.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::{is_nonce, proof};

    /// The same sum stands in the App's (`tests/voice.rs`) and the CLI's
    /// (`voiceProof.test.ts`) tests: they have to agree.
    #[test]
    fn the_app_and_the_cli_know_this_answer() {
        let nonce = "000102030405060708090a0b0c0d0e0f";
        assert!(is_nonce(nonce) && !is_nonce("") && !is_nonce(&"x".repeat(32)));
        let given = proof("127.0.0.1:8000", nonce, "made-up-token");
        assert_eq!(
            given,
            "7424f858d4901179dbe88786c7d2333d50f5c534d7f4033c296285570ef7c37f"
        );
        assert_ne!(given, proof("127.0.0.1:8001", nonce, "made-up-token"));
        assert_ne!(given, proof("127.0.0.1:8000", nonce, "another-token"));
    }
}
