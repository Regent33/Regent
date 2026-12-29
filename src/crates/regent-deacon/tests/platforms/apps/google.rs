//! Google Chat: every request carries a token signed with one of Google's own
//! keys, whose public half is on the web. Here with a key made for the test.

use super::{Sent, number, sent, signed::now};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use rsa::RsaPrivateKey;
use rsa::pkcs1::{EncodeRsaPrivateKey, LineEnding};
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};
use std::sync::OnceLock;

fn key() -> &'static RsaPrivateKey {
    static KEY: OnceLock<RsaPrivateKey> = OnceLock::new();
    KEY.get_or_init(|| RsaPrivateKey::new(&mut rand_core::OsRng, 2048).unwrap())
}

/// What Google publishes.
pub fn public_keys() -> Value {
    let part = |bytes: Vec<u8>| URL_SAFE_NO_PAD.encode(bytes);
    let (n, e) = (key().n().to_bytes_be(), key().e().to_bytes_be());
    json!({"keys": [{"kid": "made-up", "kty": "RSA", "alg": "RS256", "n": part(n), "e": part(e)}]})
}

/// `project`: the number of the Google project the token is for.
pub fn chat(words: &str, project: &str) -> Sent {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("made-up".to_owned());
    let until = now().parse::<i64>().unwrap() + 600;
    let claims = json!({"iss": "chat@system.gserviceaccount.com", "aud": project, "exp": until});
    let pem = key().to_pkcs1_pem(LineEnding::LF).unwrap();
    let signer = EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap();
    let token = encode(&header, &claims, &signer).unwrap();
    let message = json!({"name": format!("spaces/1/messages/{}", number()), "text": words, "sender": {"name": "users/1"}, "space": {"name": "spaces/1"}});
    let body = json!({"type": "MESSAGE", "message": message}).to_string();
    sent(vec![("authorization", format!("Bearer {token}"))], body)
}
