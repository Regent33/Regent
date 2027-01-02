use super::*;
use std::process::Command;

fn reg(args: &[&str]) {
    let out = Command::new("reg").args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
}

/// On a key of its own, never the real one.
#[test]
fn a_registry_key_is_closed_to_sandboxes_and_opened_again() {
    let name = format!("RegentTest-{}", std::process::id());
    let (key, full) = (
        format!(r"CURRENT_USER\Software\{name}"),
        format!(r"HKCU\Software\{name}"),
    );
    reg(&["add", &full, "/f"]);
    let denies = || dacl_of(SE_REGISTRY_KEY, &wide(&key)).unwrap().contains(ANY);
    let before = dacl_of(SE_REGISTRY_KEY, &wide(&key)).unwrap();
    mark(SE_REGISTRY_KEY, &wide(&key), KEY_CHANGES, true).unwrap();
    let closed = denies();
    reg(&["add", &full, "/v", "mine", "/d", "still goes", "/f"]);
    mark(SE_REGISTRY_KEY, &wide(&key), KEY_CHANGES, false).unwrap();
    let after = dacl_of(SE_REGISTRY_KEY, &wide(&key)).unwrap();
    reg(&["delete", &full, "/f"]);
    assert!(closed);
    // Windows adds a mark of its own in front of the entries.
    let entries = |text: &str| text[text.find('(').unwrap()..].to_owned();
    assert_eq!(entries(&before), entries(&after), "nothing is left");
    mark(SE_REGISTRY_KEY, &wide(&key), KEY_CHANGES, true).unwrap(); // one that isn't there
}

/// Whoever differs in one bit stays out, and nobody is kept out by his own.
#[test]
fn a_folder_denies_what_others_carry_and_never_its_own() {
    let mine: Vec<String> = carried("S-1-5-21-1-1", "S-1-5-21-2-1");
    let no: Vec<String> = spelled(Of::Workspace, "S-1-5-21-1-1", true).collect();
    assert!(no.iter().all(|sid| !mine.contains(sid)));
    let theirs = carried("S-1-5-21-1-2", "S-1-5-21-2-2");
    assert!(no.iter().any(|sid| theirs.contains(sid)));
}
