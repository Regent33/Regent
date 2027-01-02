#[allow(unused_imports)]
use super::*;

// The pin decision the GUI uninstaller never had. Cases mirror
// scripts/tests/verify-install.ps1 one for one, so the two uninstall paths
// are provably answering the same question.
#[test]
#[cfg(windows)]
fn pin_decision_matches_the_shell_uninstaller() {
    let bin = Path::new(r"C:\Program Files\Regent\bin");
    let always = |_: &Path| true;
    let never = |_: &Path| false;

    // Inside the bin dir being deleted: ours, remove it.
    assert!(pin_is_removable(
        r"C:\Program Files\Regent\bin\regent-deacon.exe",
        bin,
        &always
    ));
    // Same directory, written with forward slashes or a stray quote.
    assert!(pin_is_removable(
        "C:/Program Files/Regent/bin/regent-deacon.exe",
        bin,
        &always
    ));
    assert!(pin_is_removable(
        "\"C:\\Program Files\\Regent\\bin\\regent-deacon.exe\"",
        bin,
        &always
    ));
    // Case differences are the same path on Windows.
    assert!(pin_is_removable(
        r"c:\program files\regent\BIN\regent-deacon.exe",
        bin,
        &always
    ));
    // Another install, and its target really is there: keep it.
    assert!(!pin_is_removable(
        r"D:\Other\Regent\bin\regent-deacon.exe",
        bin,
        &always
    ));
    // Another install whose target has gone: stale, remove it.
    assert!(pin_is_removable(
        r"D:\Other\Regent\bin\regent-deacon.exe",
        bin,
        &never
    ));
    // Nothing pinned.
    assert!(!pin_is_removable("", bin, &always));
    assert!(!pin_is_removable("   ", bin, &always));
}

#[test]
#[cfg(windows)]
fn env_references_expand_and_unknown_names_survive() {
    let root = std::env::var("SystemRoot").expect("SystemRoot is always set on Windows");
    assert_eq!(expand_env("%SystemRoot%\\x"), format!("{root}\\x"));
    // An unknown name must not collapse to nothing — that could turn a
    // pin for another install into a path that looks like ours.
    assert_eq!(
        expand_env("%REGENT_NOT_A_REAL_VAR%\\x"),
        "%REGENT_NOT_A_REAL_VAR%\\x"
    );
    assert_eq!(expand_env("no percent signs"), "no percent signs");
    assert_eq!(expand_env("dangling % sign"), "dangling % sign");
}

#[test]
#[cfg(not(windows))]
fn sh_lit_escapes_quotes() {
    assert_eq!(sh_lit("/opt/Regent"), "'/opt/Regent'");
    assert_eq!(sh_lit("/home/o'brien/Regent"), r"'/home/o'\''brien/Regent'");
    assert_eq!(sh_lit("'; rm -rf /; '"), r"''\''; rm -rf /; '\'''");
}

/// The program is gone before its command is, so the link leads to nothing
/// by then. It used to stay behind.
#[test]
#[cfg(unix)]
fn the_command_goes_with_its_regent_and_another_regents_stays() {
    let base = std::env::temp_dir().join(format!("regent-link-{}", std::process::id()));
    let (gone, other) = (base.join("gone"), base.join("other"));
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("regent-cli"), "").unwrap();
    let link = base.join("regent");
    std::os::unix::fs::symlink(gone.join("bin/regent-cli"), &link).unwrap();
    let removed = remove_link(&link, &gone) && link.symlink_metadata().is_err();
    std::os::unix::fs::symlink(other.join("regent-cli"), &link).unwrap();
    let kept = !remove_link(&link, &gone) && link.exists();
    let _ = std::fs::remove_dir_all(&base);
    assert!(removed, "the dead link is still there");
    assert!(kept, "another Regent lost its command");
}
