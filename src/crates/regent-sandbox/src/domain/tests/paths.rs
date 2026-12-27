use super::*;

#[test]
fn normalize_reduces_windows_spellings_to_one_form() {
    let cases = [
        (r"\\?\C:\Users\me\.ssh", r"C:\Users\me\.ssh"),
        (r"\\.\C:\Users\me", r"C:\Users\me"),
        (r"\\?\UNC\server\share\x", r"\\server\share\x"),
        (r"\\localhost\C$\Users\me\.ssh", r"C:\Users\me\.ssh"),
        (r"\\LOCALHOST\c$\Users", r"C:\Users"),
        (r"\\127.0.0.1\D$\x", r"D:\x"),
        (r"\\?\UNC\localhost\C$\Users\me", r"C:\Users\me"),
        (r"\\[::1]\C$\x", r"\\[::1]\C$\x"),
        (r"\\server\share\x", r"\\server\share\x"),
        (r"C:\plain", r"C:\plain"),
        ("/home/me/.ssh", "/home/me/.ssh"),
    ];
    for (given, want) in cases {
        assert_eq!(normalize(given), want, "{given}");
    }
}

#[test]
fn a_remote_share_is_unc_and_a_local_alias_is_not() {
    assert!(is_unc(Path::new(r"\\server\share\x")));
    assert!(
        !is_unc(Path::new(r"\\localhost\C$\x")),
        "an alias normalizes to a drive path"
    );
    assert!(!is_unc(Path::new(r"C:\x")));
    assert!(!is_unc(Path::new("/home/me")));
}

#[test]
fn within_matches_whole_components_only() {
    let root = Path::new("/home/me/.ssh");
    assert!(within(Path::new("/home/me/.ssh"), root));
    assert!(within(Path::new("/home/me/.ssh/id_rsa"), root));
    assert!(!within(Path::new("/home/me/.ssh-keys/id_rsa"), root));
    assert!(!within(Path::new("/home/me"), root));
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn within_ignores_case_where_the_filesystem_does() {
    assert!(within(
        Path::new("/Home/Me/.SSH/id"),
        Path::new("/home/me/.ssh")
    ));
}

#[test]
fn dotdot_is_folded_for_a_path_that_does_not_exist() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("a");
    std::fs::create_dir_all(&root).unwrap();
    let want = resolve_root(&root).join("new.txt");
    let got = forms(&root.join("b").join("..").join("new.txt")).unwrap();
    assert!(got.contains(&want), "{got:?} should contain {want:?}");
}

#[test]
fn a_missing_root_is_kept_as_written() {
    let t = tempfile::tempdir().unwrap();
    let missing = t.path().join("no").join("such");
    assert!(resolve_root(&missing).ends_with(Path::new("no").join("such")));
}
