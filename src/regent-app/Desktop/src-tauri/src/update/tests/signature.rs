//! The check itself, with the example of RFC 8032, 7.1, test 2: the message is
//! the one letter "r". The terminal app checks the same one.

use super::{read, signed, signers};
use ed25519_dalek::VerifyingKey;

const PUBLIC: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";
const OTHER: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
const SIGNED: &str = "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
                      085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00";

fn keys(public: &[&str]) -> Vec<VerifyingKey> {
    let list: Vec<_> = (public.iter())
        .map(|key| serde_json::json!({ "id": "test", "public": key }))
        .collect();
    read(&serde_json::to_string(&list).unwrap()).unwrap()
}

#[test]
fn a_signature_counts_for_its_own_text_and_its_own_key_only() {
    let mine = keys(&[OTHER, PUBLIC]);
    assert!(signed(b"r", SIGNED.as_bytes(), &mine));
    assert!(signed(b"r", format!("{SIGNED}\n").as_bytes(), &mine));
    assert!(!signed(b"s", SIGNED.as_bytes(), &mine));
    assert!(!signed(b"r", SIGNED.as_bytes(), &keys(&[OTHER])));
    assert!(!signed(b"r", SIGNED.as_bytes(), &[]));
    for wrong in ["", "yes", &SIGNED[2..], &SIGNED.replace('9', "g")] {
        assert!(!signed(b"r", wrong.as_bytes(), &mine), "{wrong}");
    }
}

#[test]
fn the_list_that_is_built_in_can_be_read_and_a_broken_one_is_never_empty() {
    assert!(signers().is_some());
    for broken in ["", "{}", r#"[{"id":"a"}]"#, r#"[{"public":"3d40"}]"#] {
        assert!(read(broken).is_none(), "{broken}");
    }
}
