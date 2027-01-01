//! Sandbox critic I2 and I7: what of a home a session may read, and which
//! folders it may never be given to write.

use super::*;

/// The critic's 19 readable stand-ins (I2), relative to the home folder.
pub const STAND_INS: &[&str] = &[
    ".regent/.env.bak",
    ".regent/config.yaml",
    ".regent/config.yaml.bak-20261101",
    ".regent/gateway-auth.json",
    ".regent/state.db",
    ".regent/logs/regent.log",
    ".git-credentials",
    ".npmrc",
    ".docker/config.json",
    "AppData/Roaming/GitHub CLI/hosts.yml",
    ".config/gh/hosts.yml",
    ".claude/.credentials.json",
    ".codex/auth.json",
    ".kube/config",
    ".azure/msal_token_cache.json",
    "_netrc",
    ".cargo/credentials.toml",
    ".pypirc",
    "AppData/Roaming/Code/User/globalStorage/state.vscdb",
];

#[test]
fn every_stand_in_and_every_regent_home_is_unreadable_but_the_sessions_area() {
    let e = env();
    let roots = Roots {
        workspace: e.roots.regent_home.join("workspaces").join("s1"),
        ..e.roots.clone()
    };
    fs::create_dir_all(&roots.workspace).unwrap();
    let others = [
        ".regent-profiles/work/.env",
        ".regent/workspaces/s2/notes.md",
    ];
    for rel in STAND_INS.iter().chain(&others) {
        let path = roots.home.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "secret").unwrap();
    }
    let p = Policy::default().resolve(&roots);
    for rel in STAND_INS.iter().filter(|rel| is_here(rel)) {
        assert!(!p.can_read(&roots.home.join(rel)), "read {rel}");
    }
    for rel in [
        ".regent-profiles/work/.env",
        ".regent/workspaces/s2/notes.md",
    ] {
        assert!(!p.can_read(&roots.home.join(rel)), "read {rel}");
    }
    assert!(p.can_read(&roots.workspace.join("main.rs")), "its own area");
    assert!(
        p.can_write(&roots.workspace.join("main.rs")),
        "its own area"
    );
}

/// Sandbox critic I7: a workspace that would make the home, a drive, a
/// Regent home or a system folder writable is refused before any grant.
#[test]
fn a_workspace_over_home_a_drive_a_regent_home_or_the_system_is_refused() {
    let e = env();
    let with = |workspace: PathBuf| {
        Policy::default()
            .resolve(&Roots {
                workspace,
                ..e.roots.clone()
            })
            .refusal()
    };
    let system = if cfg!(windows) { r"C:\Windows" } else { "/usr" };
    let drive = if cfg!(windows) { r"C:\" } else { "/" };
    for bad in [
        e.roots.home.clone(),
        e.roots.home.parent().unwrap().to_path_buf(),
        e.roots.regent_home.clone(),
        PathBuf::from(drive),
        PathBuf::from(system).join("Temp"),
    ] {
        assert!(
            with(bad.clone()).is_some(),
            "{} was accepted",
            bad.display()
        );
    }
    assert_eq!(with(e.roots.workspace.clone()), None);
    assert_eq!(
        with(e.roots.regent_home.join("workspaces").join("s1")),
        None
    );
}

/// Sandbox critic r2 CR4: a Regent home is denied whole, and it and the
/// folders on the way into the session's area list (names only), so tools
/// that resolve a path name by name still reach the workspace.
#[test]
fn a_regent_home_is_denied_whole_and_lists_on_the_way_in() {
    let e = env();
    let ws = e.roots.regent_home.join("workspaces").join("s1");
    fs::create_dir_all(&ws).unwrap();
    let roots = Roots {
        workspace: ws.clone(),
        ..e.roots.clone()
    };
    let p = Policy::default().resolve(&roots);
    let home = paths::resolve_root(&e.roots.regent_home);
    assert!(p.denied_reads().contains(&home), "{:?}", p.denied_reads());
    let listable = p.listable();
    assert!(listable.contains(&home));
    assert!(listable.contains(&home.join("workspaces")));
    assert!(!listable.iter().any(|l| l.ends_with("s1")), "{listable:?}");
    assert!(!p.can_read(&e.roots.regent_home.join("workspaces").join("s9").join("x")));
    assert!(p.can_read(&ws.join("x")));
}

/// The blind tester's (2026-12-28): 43 of 46 could be read, on Windows.
#[test]
fn the_sign_ins_of_the_programs_people_have_are_unreadable() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    for rel in [
        ".gemini/oauth_creds.json",
        ".config/rclone/rclone.conf",
        "AppData/Roaming/rclone/rclone.conf",
        ".terraform.d/credentials.tfrc.json",
        ".vault-token",
        ".pgpass",
        "AppData/Roaming/postgresql/pgpass.conf",
        "AppData/Roaming/Cursor/User/globalStorage/state.vscdb",
        "Library/Application Support/Cursor/User/globalStorage/state.vscdb",
        ".config/Cursor/User/globalStorage/state.vscdb",
        "AppData/Roaming/Code - Insiders/User/globalStorage/state.vscdb",
        "AppData/Roaming/Thunderbird/Profiles/x/logins.json",
        ".thunderbird/x/logins.json",
        "AppData/Local/Vivaldi/User Data/x",
        "AppData/Local/Google/Chrome SxS/User Data/x",
        "AppData/Roaming/discord/Local Storage/x",
        "AppData/Roaming/Slack/x",
        "Library/Application Support/Slack/x",
        ".config/Slack/x",
        "AppData/Roaming/Telegram Desktop/tdata/x",
        ".local/share/TelegramDesktop/tdata/x",
        "AppData/Roaming/xdg.config/.wrangler/config/default.toml",
        "AppData/Roaming/FileZilla/sitemanager.xml",
        "AppData/Roaming/jupyter/runtime/jpserver-1.json",
        ".var/app/org.mozilla.firefox/x",
    ]
    .into_iter()
    .filter(|rel| is_here(rel))
    {
        assert!(!p.can_read(&e.roots.home.join(rel)), "read {rel}");
    }
    // What a build needs, and an editor's settings, stay readable.
    for rel in [
        "AppData/Roaming/NuGet/NuGet.Config",
        ".m2/settings.xml",
        ".gradle/gradle.properties",
        "AppData/Roaming/Code/User/settings.json",
        ".fly/bin/flyctl",
    ] {
        assert!(p.can_read(&e.roots.home.join(rel)), "closed {rel}");
    }
}

/// A browser installed for one person has its program beside its profile. With
/// the whole folder closed, Brave's own low-integrity processes couldn't read
/// it, and it crashed at the start (2027-01-01).
#[test]
fn of_a_browser_only_the_profile_is_closed() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let browsers = [
        "Google/Chrome",
        "Google/Chrome Beta",
        "Google/Chrome Dev",
        "Google/Chrome SxS",
        "Chromium",
        "Microsoft/Edge",
        "Microsoft/Edge SxS",
        "BraveSoftware/Brave-Browser",
        "BraveSoftware/Brave-Browser-Beta",
        "BraveSoftware/Brave-Browser-Nightly",
        "BraveSoftware/Brave-Origin",
        "Vivaldi",
    ];
    for browser in browsers {
        let folder = e.roots.home.join("AppData/Local").join(browser);
        let logins = folder.join("User Data/Default/Login Data");
        assert_eq!(p.can_read(&logins), !is_here("AppData/"), "{browser}");
        assert!(
            p.can_read(&folder.join("Application/1.0/x.dll")),
            "{browser}"
        );
    }
}
