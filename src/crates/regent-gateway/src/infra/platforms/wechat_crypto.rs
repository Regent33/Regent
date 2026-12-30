//! WeChat / WeCom message crypto (WXBizMsgCrypt), isolated so the primitives
//! are unit-tested directly. Per the WeChat Open Platform spec:
//!
//! - **AESKey** = `base64(EncodingAESKey + "=")` (32 bytes); **IV** = AESKey[..16].
//! - **Decrypt:** AES-256-CBC → `[16 random][4-byte BE len][message][appid]`, padded
//!   to a multiple of **32** bytes, not to AES's 16.
//! - **Signature** (`signature` / `msg_signature`): `SHA1_hex` of the
//!   lexicographically sorted parts (`token`, `timestamp`, `nonce`, and the
//!   `Encrypt` blob for messages) concatenated.

use aes::cipher::{BlockDecryptMut, KeyIvInit, block_padding::NoPadding};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha1::{Digest, Sha1};

type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;

/// `SHA1_hex` of the sorted parts concatenated.
#[must_use]
pub fn signature(parts: &[&str]) -> String {
    let mut sorted = parts.to_vec();
    sorted.sort_unstable();
    let mut hasher = Sha1::new();
    for part in sorted {
        hasher.update(part.as_bytes());
    }
    hex::encode(hasher.finalize())
}

/// Constant-time byte comparison — no early-exit timing leak when checking a
/// computed signature against the attacker-supplied one.
#[must_use]
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Decrypts a WXBizMsgCrypt `Encrypt` blob to the inner message bytes
/// (unwrapping the `[16 random][4-byte BE len][message][appid]` envelope).
/// Fails closed on any malformed input.
#[must_use]
pub fn decrypt(encoding_aes_key: &str, encrypt_b64: &str) -> Option<Vec<u8>> {
    let key = STANDARD
        .decode(format!("{}=", encoding_aes_key.trim()))
        .ok()?;
    if key.len() != 32 {
        return None;
    }
    let mut buf = STANDARD.decode(encrypt_b64.trim()).ok()?;
    let plain = Aes256CbcDec::new_from_slices(&key, &key[..16])
        .ok()?
        // The length inside says where the message ends. A 16-byte unpadder
        // refuses their padding of 17 to 32: half of all real messages.
        .decrypt_padded_mut::<NoPadding>(&mut buf)
        .ok()?;
    if plain.len() < 20 {
        return None;
    }
    let len = u32::from_be_bytes([plain[16], plain[17], plain[18], plain[19]]) as usize;
    let end = 20usize.checked_add(len)?;
    plain.get(20..end).map(<[u8]>::to_vec)
}

/// Extracts a flat XML field's value, unwrapping a `<![CDATA[...]]>` wrapper.
#[must_use]
pub fn xml_field<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let start = xml.find(&format!("<{tag}>"))? + tag.len() + 2;
    let end = xml[start..].find(&format!("</{tag}>"))? + start;
    let inner = xml[start..end].trim();
    Some(
        inner
            .strip_prefix("<![CDATA[")
            .and_then(|s| s.strip_suffix("]]>"))
            .unwrap_or(inner),
    )
}

/// The number of the message in `xml`: both apps send one again, with the same
/// number, when nobody answers within five seconds.
pub(crate) fn message_id(xml: &str) -> Vec<(String, String)> {
    let id = xml_field(xml, "MsgId").map(|id| ("message".to_owned(), id.to_owned()));
    id.into_iter().collect()
}

/// What a WeChat or WeCom message holds instead of words, by its `MsgType`.
pub(crate) fn sent_instead(kind: Option<&str>) -> Option<&'static str> {
    Some(match kind? {
        "image" => "a picture",
        "voice" => "a voice message",
        "video" | "shortvideo" => "a video",
        "file" => "a file",
        "location" => "a place on the map",
        _ => return None,
    })
}

#[cfg(test)]
pub(crate) fn encrypt(encoding_aes_key: &str, message: &[u8], appid: &str) -> String {
    use aes::cipher::BlockEncryptMut;
    type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;
    let key = STANDARD
        .decode(format!("{}=", encoding_aes_key.trim()))
        .unwrap();
    let mut plain = Vec::new();
    plain.extend_from_slice(&[7u8; 16]); // 16 "random" bytes
    plain.extend_from_slice(
        &u32::try_from(message.len())
            .expect("message length fits u32")
            .to_be_bytes(),
    );
    plain.extend_from_slice(message);
    plain.extend_from_slice(appid.as_bytes());
    let pad = 32 - plain.len() % 32;
    plain.resize(plain.len() + pad, u8::try_from(pad).unwrap());
    let plain_len = plain.len();
    let mut buf = plain;
    let ciphertext = Aes256CbcEnc::new_from_slices(&key, &key[..16])
        .unwrap()
        .encrypt_padded_mut::<NoPadding>(&mut buf, plain_len)
        .unwrap();
    STANDARD.encode(ciphertext)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aes_key() -> String {
        // A valid 43-char EncodingAESKey: base64 of 32 bytes minus the trailing '='.
        STANDARD.encode([42u8; 32]).trim_end_matches('=').to_owned()
    }

    #[test]
    fn signature_is_sorted_sha1() {
        let sig = signature(&["zzz", "aaa", "mmm"]);
        let mut h = Sha1::new();
        h.update(b"aaammmzzz");
        assert_eq!(sig, hex::encode(h.finalize()));
    }

    #[test]
    fn ct_eq_matches_only_on_equal_bytes() {
        assert!(ct_eq(b"abc", b"abc"));
        assert!(!ct_eq(b"abc", b"abd"));
        assert!(!ct_eq(b"abc", b"abcd")); // length mismatch fails closed
    }

    #[test]
    fn decrypt_round_trips_and_fails_closed() {
        let key = aes_key();
        // Every length: their padding goes up to 32.
        for n in 0..40 {
            let words = "x".repeat(n);
            let blob = encrypt(&key, words.as_bytes(), "wxappid");
            assert_eq!(decrypt(&key, &blob).unwrap(), words.as_bytes(), "{n}");
        }
        let blob = encrypt(&key, b"hello wechat", "wxappid");
        assert!(decrypt(&key, "not-base64!!!").is_none());
        assert!(decrypt("short", &blob).is_none());
    }

    #[test]
    fn xml_field_handles_cdata_and_plain() {
        let xml = "<xml><Encrypt><![CDATA[abc]]></Encrypt><MsgType>text</MsgType></xml>";
        assert_eq!(xml_field(xml, "Encrypt"), Some("abc"));
        assert_eq!(xml_field(xml, "MsgType"), Some("text"));
        assert_eq!(xml_field(xml, "Missing"), None);
    }
}
