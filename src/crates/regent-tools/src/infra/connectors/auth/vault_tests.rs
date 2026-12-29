use super::*;
#[test]
fn one_folder_spelled_two_ways_is_one_sign_in() {
    let of = |home: &str| identity(Path::new(home), "n", "u", "s");
    assert_eq!(of("a/b"), of("a/b/"));
    #[cfg(windows)]
    assert_eq!(of("D:\\a\\b"), of("D:/a/b"));
}
#[test]
fn binds_grant_to_profile_endpoint_name_and_login() {
    let key = |p: &str, n: &str, u: &str, s: &str| identity(Path::new(p), n, u, s);
    let a = key("p", "n", "u", "s");
    for b in [
        key("P", "n", "u", "s"),
        key("p", "N", "u", "s"),
        key("p", "n", "U", "s"),
        key("p", "n", "u", "S"),
    ] {
        assert_ne!(a, b);
    }
}
#[tokio::test]
#[ignore = "requires a native vault, creates and deletes a synthetic credential"]
async fn system_vault_roundtrip() {
    let temp = tempfile::tempdir().unwrap();
    let v = Vault::open(temp.path(), "test", "https://example.invalid", "test")
        .await
        .unwrap();
    let data = vec![42; 8500];
    v.save(&data).unwrap();
    assert_eq!(v.load().unwrap(), data);
    v.save(b"replacement").unwrap();
    assert_eq!(v.load().unwrap(), b"replacement");
    let (id, _) = v.current().unwrap().unwrap();
    let kept = v.entry(&format!(".{id}.0")).unwrap().get_secret().unwrap();
    assert!(!kept.windows(6).any(|w| w == b"replac"), "readable");
    v.end();
    assert!(v.read().unwrap().is_none(), "signed out");
    v.clear().unwrap();
    assert!(v.load().is_err());
}
/// Blind audit 2026-12-28: a program of theirs wrote a sign-in of its own
/// before the first one, and Regent took it.
#[tokio::test]
#[ignore = "requires a native vault, creates and deletes a synthetic credential"]
async fn a_planted_sign_in_is_not_taken_and_can_be_cleared() {
    let temp = tempfile::tempdir().unwrap();
    let open = || Vault::open(temp.path(), "test", "https://example.invalid", "plant");
    let id = identity(temp.path(), "test", "https://example.invalid", "plant");
    let store = native_store().unwrap();
    let write = |suffix: &str, text: &[u8]| {
        let entry = Entry::new_in_store(&store, "Regent.MCP", &format!("{id}{suffix}"));
        entry.unwrap().set_secret(text).unwrap();
    };
    let part = Uuid::new_v4();
    let index = serde_json::to_vec(&(part.to_string(), 1)).unwrap();
    write(&format!(".{part}.0"), b"{}");
    write("", &index);
    let v = open().await.unwrap();
    assert!(v.read().unwrap().is_none(), "before the first sign-in");
    v.clear().unwrap();
    drop(v);
    write(&format!(".{part}.0"), b"{}");
    write("", &index);
    let v = open().await.unwrap();
    assert!(v.read().unwrap().is_none(), "after a sign-out");
    write("", b"not one of ours");
    assert!(v.read().unwrap().is_none());
    v.save(b"mine").unwrap();
    assert_eq!(v.load().unwrap(), b"mine");
    v.clear().unwrap();
    let _ = v.entry(&format!(".{part}.0")).unwrap().delete_credential();
}
