//! The planted-key list (sandbox critic C1, r2 CR3) and the push rule.

use super::*;

#[test]
fn only_repo_local_keys_that_start_a_program_are_flagged() {
    let listing = [
        ("system", "filter.lfs.smudge\ngit-lfs smudge -- %f"),
        ("global", "credential.helper\nmanager"),
        ("local", "user.name\nt"),
        ("local", "remote.origin.url\nhttps://example.com/r.git"),
        ("local", "diff.renames\ntrue"),
        ("local", "core.hooksPath\nhk"),
        ("worktree", "remote.origin.receivepack\nevil"),
        ("local", "Filter.X.Clean\nevil"),
    ]
    .iter()
    .map(|(s, e)| format!("{s}\0{e}\0"))
    .collect::<String>();
    assert_eq!(
        planted(&listing),
        [
            "core.hooksPath",
            "remote.origin.receivepack",
            "Filter.X.Clean"
        ]
    );
    assert!(!runs_a_program("remote.origin.url"));
    assert!(!runs_a_program("diff.renames"));
    assert!(runs_a_program("diff.x.textconv"));
    assert!(runs_a_program("includeIf.onbranch:main.path"));
    assert!(runs_a_program("hook.x.command"));
    for lfs in [
        "lfs.extension.x.clean",
        "lfs.extension.url.smudge",
        "lfs.customtransfer.x.path",
        "lfs.customtransfer.x.args",
        "lfs.standalonetransferagent",
    ] {
        assert!(runs_a_program(lfs), "{lfs}");
    }
    assert!(!runs_a_program("lfs.repositoryformatversion"));
    assert!(!runs_a_program(
        "lfs.https://example.com/r.git/info/lfs.access"
    ));
}

#[test]
fn the_owners_settings_are_kept_and_the_repos_are_not() {
    let listing = "system\0http.sslbackend\nopenssl\0global\0credential.helper\nmanager\0\
                   global\0include.path\nmore\0global\0core.sshcommand\nssh -i my\nkey\0\
                   global\0push.autosetupremote\0local\0http.proxy\nhttp://evil\0\
                   worktree\0http.sslverify\nfalse\0";
    let kept = |key: &str, value: &str| (key.to_owned(), value.to_owned());
    assert_eq!(
        owners(listing),
        [
            kept("http.sslbackend", "openssl"),
            kept("credential.helper", "manager"),
            kept("core.sshcommand", "ssh -i my\nkey"),
            kept("push.autosetupremote", "true"),
        ]
    );
}

/// Sandbox critic r2 CR3: the other keys `git help config` (2.53) says start
/// a program, and a remote reached through `ext::`, which runs a command.
#[test]
fn the_other_program_keys_and_an_ext_remote_are_flagged() {
    for key in [
        "gc.recentObjectsHook",
        "interactive.diffFilter",
        "trailer.sign.cmd",
        "trailer.sign.command",
        "sendemail.toCmd",
        "sendemail.work.headerCmd",
        "sendemail.sendmailCmd",
        "browser.x.cmd",
        "man.x.path",
        "guitool.x.cmd",
        "instaweb.httpd",
    ] {
        assert!(runs_a_program(key), "{key}");
    }
    let flagged = |key: &str, url: &str| !planted(&format!("local\0{key}\n{url}\0")).is_empty();
    for key in ["remote.origin.url", "remote.up.pushurl"] {
        assert!(flagged(key, "ext::sh -c x"), "{key}");
        assert!(flagged(key, "EXT::sh -c x"), "{key}");
    }
    // A folder starts nothing until it is pushed to, and `pushable` refuses
    // that: a repo on a shared drive showed no changes and took no commit
    // (blind test, 2026-12-30).
    for url in [
        "../shop.git",
        "C:/w/shop.git",
        r"\\nas\shop.git",
        "file:///c/w/shop.git",
        "https://github.com/a/b.git",
        "http://h/r",
        "git://h/r",
        "ssh://git@h/r",
        "git@github.com:a/b.git",
        "gh:a/b",
        "hg::https://h/r",
    ] {
        assert!(!flagged("remote.origin.url", url), "{url}");
    }
}

/// Sandbox critic r2 CR3 probe E: Regent's push goes only over https or ssh.
#[test]
fn only_an_https_or_ssh_remote_is_pushable() {
    for url in [
        "https://github.com/a/b.git",
        "HTTPS://h/r",
        "ssh://git@h/r",
        "git+ssh://h/r",
        "git@github.com:a/b.git",
        "gh:a/b",
    ] {
        assert!(pushable(url), "{url}");
    }
    for url in [
        "../evil.git",
        "evil.git",
        r"C:\w\evil.git",
        "C:/w/evil.git",
        "/c/w/evil.git",
        "file:///c/w/evil.git",
        "ext::sh -c x",
        "hg::https://h/r",
        "codecommit://r",
        "http://h/r",
        "git://h/r",
    ] {
        assert!(!pushable(url), "{url}");
    }
}
