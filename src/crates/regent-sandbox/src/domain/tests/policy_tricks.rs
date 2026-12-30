//! Spellings of a denied path that must not get past the policy.

use super::*;

#[test]
fn dotdot_cannot_dodge_a_denied_path() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let ws = &e.roots.workspace;
    let sneaky = ws.join("..").join("..").join(".ssh").join("id_ed25519");
    assert!(!p.can_read(&sneaky));
    let deeper = ws
        .join("a")
        .join("b")
        .join("..")
        .join("..")
        .join("..")
        .join("..")
        .join(".aws");
    assert!(!p.can_read(&deeper.join("credentials")));
    // The same trick through a folder that does not exist.
    let ghost = ws
        .join("ghost")
        .join("..")
        .join("..")
        .join("..")
        .join(".ssh")
        .join("x");
    assert!(!p.can_write(&ghost));
}

#[test]
fn a_link_into_a_denied_folder_cannot_dodge_it() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let ws = &e.roots.workspace;
    link(&ws.join("keys"), &e.roots.home.join(".ssh"));
    assert!(!p.can_read(&ws.join("keys").join("id_ed25519")));
    assert!(!p.can_write(&ws.join("keys").join("planted")));
    // A link, then `..`: the OS reads this as `~/.ssh/id_ed25519` on Unix.
    fs::create_dir_all(e.roots.home.join(".ssh").join("sub")).unwrap();
    link(&ws.join("sub"), &e.roots.home.join(".ssh").join("sub"));
    assert!(!p.can_read(&ws.join("sub").join("..").join("id_ed25519")));
}

#[test]
fn a_link_then_dotdot_cannot_climb_to_a_denied_path_on_windows_either() {
    // Win32 folds `..` before it looks at links, so this reads
    // `home/.ssh/id_ed25519`; a resolver that follows the link first sees `/x`.
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let away = e._dir.path().join("elsewhere").join("a").join("b");
    fs::create_dir_all(&away).unwrap();
    link(&e.roots.workspace.join("hop"), &away);
    // hop, then three `..`: lexically proj, work, home.
    let up = e
        .roots
        .workspace
        .join("hop")
        .join("..")
        .join("..")
        .join("..")
        .join(".ssh");
    assert!(!p.can_read(&up.join("id_ed25519")), "{up:?}");
}

#[test]
fn a_dangling_link_is_refused_rather_than_trusted() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let target = e.roots.home.join(".ssh").join("gone");
    fs::create_dir_all(&target).unwrap();
    let dangle = e.roots.workspace.join("dangle");
    link(&dangle, &target);
    fs::remove_dir(&target).unwrap();
    assert!(
        !p.can_write(&dangle.join("new_key")),
        "a write through it would create the target"
    );
    assert!(!p.can_read(&dangle));
}

#[cfg(windows)]
#[test]
fn a_unc_alias_of_a_local_drive_cannot_dodge_a_denied_path() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let secret = e.roots.home.join(".ssh").join("id_ed25519");
    let local = secret.to_string_lossy().replace(r"\\?\", "");
    let (drive, rest) = local.split_at(2);
    for host in ["localhost", "127.0.0.1"] {
        let alias = format!(r"\\{host}\{}${rest}", &drive[..1]);
        assert!(!p.can_read(Path::new(&alias)), "{alias}");
    }
    let verbatim = format!(r"\\?\{local}");
    assert!(!p.can_read(Path::new(&verbatim)), "{verbatim}");
}

#[cfg(windows)]
#[test]
fn a_remote_unc_path_is_refused() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    assert!(!p.can_read(Path::new(r"\\fileserver\share\notes.txt")));
    assert!(!p.can_write(Path::new(r"\\fileserver\share\notes.txt")));
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn case_cannot_dodge_a_denied_path_that_does_not_exist_yet() {
    let e = env();
    let policy = Policy {
        deny_read: vec!["~/.vault".into()],
        ..Policy::default()
    };
    let p = policy.resolve(&e.roots);
    assert!(!p.can_read(&e.roots.home.join(".VAULT").join("x")));
}
