//! Which versions, file names, hashes and servers count.

use super::{allowed, checksum, offered, parse_version, RELEASES};
use serde_json::json;
use tauri::Url;

#[test]
fn a_version_is_three_plain_numbers() {
    assert_eq!(parse_version("0.3.10"), Some([0, 3, 10]));
    for odd in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "1.2.03",
        "1.2.x",
        "v1.2.3",
        "1.2.3-rc1",
        "1.2.3/../x",
        "1.2. 3",
        "+1.2.3",
        "1.2.1234567",
        "1..3",
        "1.2.3\n",
    ] {
        assert_eq!(parse_version(odd), None, "{odd:?}");
    }
}

#[test]
fn only_a_release_the_engine_offers_and_this_app_is_not_past_counts() {
    let answer = |available, latest: &str| json!({ "result": { "available": available, "latest": latest, "current": "0.2.0" } });
    assert_eq!(
        offered(&answer(true, "0.3.0"), "0.2.0").as_deref(),
        Some("0.3.0")
    );
    // The engine alone is behind: Setup of the App's own version repairs it.
    assert_eq!(
        offered(&answer(true, "0.2.0"), "0.2.0").as_deref(),
        Some("0.2.0")
    );
    assert_eq!(offered(&answer(false, "0.3.0"), "0.2.0"), None);
    assert_eq!(offered(&answer(true, "0.1.9"), "0.2.0"), None, "never back");
    assert_eq!(offered(&answer(true, "0.3.0/../../x"), "0.2.0"), None);
    assert_eq!(
        offered(&json!({ "error": { "code": -32601 } }), "0.2.0"),
        None
    );
}

#[test]
#[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
fn the_name_is_the_one_the_release_page_uses() {
    let name = super::setup_name("0.1.6").unwrap();
    assert_eq!(
        name,
        if cfg!(windows) {
            "Regent.Setup_0.1.6_x64-setup.exe"
        } else {
            "Regent.Setup_0.1.6_amd64.AppImage"
        }
    );
}

#[test]
fn the_hash_is_the_first_word_of_the_checksum_file() {
    let hash = "be0291a413b2e7cb7d48bcf86a64d3691f995a67b47505b5f9bcde1282d7faa2";
    let file = format!("{hash}  Regent Setup_0.1.6_x64-setup.exe\r\n");
    assert_eq!(checksum(file.as_bytes()).as_deref(), Some(hash));
    assert_eq!(
        checksum(hash.to_uppercase().as_bytes()).as_deref(),
        Some(hash)
    );
    for odd in ["", "<!doctype html>", &hash[1..], &format!("{hash}0")] {
        assert_eq!(checksum(odd.as_bytes()), None, "{odd:?}");
    }
    assert_eq!(checksum(&[0xff, 0xfe]), None);
}

#[test]
fn only_githubs_own_file_servers_may_send_it() {
    let first = Url::parse(RELEASES).unwrap();
    let to = |address: &str| allowed(&first, &Url::parse(address).unwrap());
    assert!(to("https://github.com/Regent33/Regent/releases/download/x"));
    assert!(to("https://release-assets.githubusercontent.com/a?b=c"));
    assert!(to("https://objects.githubusercontent.com/a"));
    for foreign in [
        "https://example.com/a",
        "http://github.com/a",
        "http://release-assets.githubusercontent.com/a",
        "https://release-assets.githubusercontent.com:8443/a",
        "https://release-assets.githubusercontent.com.example.com/a",
        "https://github.com@example.com/a",
        "https://raw.githubusercontent.com/a",
        "file:///C:/a.exe",
    ] {
        assert!(!to(foreign), "{foreign}");
    }
}
