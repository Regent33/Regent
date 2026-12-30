//! Path-jail behaviour for `ToolContext::resolve`. Split from `entities.rs`
//! (file-size rule); same module tree via #[path].

use super::*;

use crate::domain::contracts::DenyAll;

fn ctx_sandboxed(root: &Path) -> ToolContext {
    ToolContext::new_sandboxed(root.to_path_buf(), root.to_path_buf(), Arc::new(DenyAll))
}

#[test]
fn unsandboxed_resolve_is_unrestricted() {
    let cwd = std::env::temp_dir();
    let ctx = ToolContext::new(cwd.clone(), Arc::new(DenyAll));
    assert!(!ctx.is_sandboxed());
    // A relative path joins to cwd; resolution never errors without a jail.
    assert_eq!(ctx.resolve("a/b.txt").unwrap(), cwd.join("a/b.txt"));
}

#[test]
fn sandbox_allows_paths_inside_root_and_rejects_escapes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ctx = ctx_sandboxed(root);
    assert!(ctx.is_sandboxed());

    // Inside the root (existing dir + a not-yet-created file) is allowed.
    let inside = ctx.resolve("sub/new.txt").expect("inside root");
    assert!(inside.starts_with(root.canonicalize().unwrap()));

    // `..` traversal is rejected (platform-independent).
    assert!(ctx.resolve("../escape.txt").is_err());
    assert!(ctx.resolve("sub/../../escape.txt").is_err());

    // An absolute path outside the root is rejected (built from the root's
    // parent so it's genuinely absolute on every platform).
    let outside = root.parent().unwrap().join("outside.txt");
    assert!(ctx.resolve(outside.to_str().unwrap()).is_err());
}

/// The owner was sent to open a folder that was open all along (2026-12-30).
#[test]
fn a_refusal_names_the_folders_that_are_open() {
    let (work, past) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let ctx = ctx_sandboxed(work.path()).allow_subtree(past.path().to_path_buf());
    let away = std::env::temp_dir().join("elsewhere");
    let why = ctx.resolve(away.to_str().unwrap()).unwrap_err().to_string();
    assert!(why.contains(&past.path().display().to_string()), "{why}");
}

#[test]
fn allow_subtree_widens_the_jail_to_exactly_that_subtree() {
    let jail = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let artifacts = home.path().join("artifacts");
    std::fs::create_dir_all(&artifacts).unwrap();
    let ctx = ctx_sandboxed(jail.path()).allow_subtree(artifacts.clone());

    // The jail and the extra subtree are both writable…
    assert!(ctx.resolve("inside.txt").is_ok());
    let shot = artifacts.join("shot.png");
    assert!(ctx.resolve(shot.to_str().unwrap()).is_ok());
    // …but the subtree's PARENT (where .env/state.db live) stays out.
    let env = home.path().join(".env");
    assert!(ctx.resolve(env.to_str().unwrap()).is_err());

    // allow_subtree on an unsandboxed context stays unrestricted.
    let open =
        ToolContext::new(jail.path().to_path_buf(), Arc::new(DenyAll)).allow_subtree(artifacts);
    assert!(!open.is_sandboxed());
}

/// Critic round 2: the owner's settings, keys and state are never a tool's to
/// touch, jailed or not, whatever the jail is rooted at. A session started in
/// `~` used to have `~/.regent/.env` inside its own jail.
#[test]
fn regent_home_settings_keys_and_state_are_sealed_for_every_context() {
    let home = tempfile::tempdir().unwrap();
    let regent = home.path().join(".regent");
    std::fs::create_dir_all(regent.join("skills")).unwrap();
    std::fs::write(regent.join(".env"), "K=v").unwrap();
    std::fs::write(regent.join("config.yaml"), "x: 1").unwrap();
    let jailed_at_home = ctx_sandboxed(home.path()).with_regent_home(regent.clone());
    let open = ToolContext::new(home.path().to_path_buf(), Arc::new(DenyAll))
        .with_regent_home(regent.clone());
    for ctx in [&jailed_at_home, &open] {
        for path in [
            ".regent/.env",
            ".regent/config.yaml",
            ".regent/state.db",
            ".regent/state.db-wal",
            ".regent/.ENV",
            ".regent/config.yaml::$DATA",
            ".regent/.env.",
            ".regent/skills/../.env",
        ] {
            assert!(ctx.resolve(path).is_err(), "reached {path}");
        }
        let absolute = regent.join(".env");
        assert!(ctx.resolve(absolute.to_str().unwrap()).is_err());
        // Critic round 3 #3: the whole home is the owner's (schedules, skills,
        // pairings, updates), except the folders tools work in.
        for path in [
            ".regent/cron/jobs.json",
            ".regent/skills/x/SKILL.md",
            ".regent/gateway-auth.json",
            ".regent/update/cache.json",
        ] {
            assert!(ctx.resolve(path).is_err(), "reached {path}");
        }
        for path in [
            ".regent/artifacts/a.pdf",
            ".regent/attachments/photo.png",
            ".regent/logs/regent.log",
        ] {
            assert!(ctx.resolve(path).is_ok(), "blocked {path}");
        }
    }
}

/// Critic I1: a chat-platform session writes only in its own artifacts area,
/// never where the owner's work lives, even when its working folder holds the
/// whole artifacts tree (the App starts the deacon in `artifacts/`).
#[test]
fn an_untrusted_session_reaches_only_its_own_artifacts_area() {
    let regent = tempfile::tempdir().unwrap();
    let artifacts = regent.path().join("artifacts");
    let chat = artifacts.join(CHAT_ARTIFACTS);
    std::fs::create_dir_all(&chat).unwrap();
    let stranger = ctx_sandboxed(&artifacts)
        .with_regent_home(regent.path().to_path_buf())
        .with_artifacts_dir(chat.clone())
        .untrusted();
    for path in ["create/pricing/index.html", "report/a.pdf", "notes.md"] {
        assert!(stranger.resolve(path).is_err(), "reached {path}");
    }
    let mine = chat.join("create/pricing/index.html");
    assert!(stranger.resolve(mine.to_str().unwrap()).is_ok());
    // The owner's own session in the same folder keeps the whole tree.
    let owner = ctx_sandboxed(&artifacts)
        .with_regent_home(regent.path().to_path_buf())
        .with_artifacts_dir(artifacts.clone());
    assert!(owner.resolve("create/pricing/index.html").is_ok());
}

/// A chat-platform session reaches nothing of a Regent home but its own area:
/// started in `~`, it used to read the owner's `regent.log` and attachments.
#[test]
fn an_untrusted_session_reaches_nothing_in_a_regent_home_but_its_area() {
    let home = tempfile::tempdir().unwrap();
    let regent = home.path().join(".regent");
    let chat = regent.join("artifacts").join(CHAT_ARTIFACTS);
    std::fs::create_dir_all(regent.join("logs")).unwrap();
    std::fs::create_dir_all(regent.join("attachments")).unwrap();
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(regent.join("logs/regent.log"), "owner log").unwrap();
    std::fs::write(regent.join("attachments/x"), "owner photo").unwrap();
    let stranger = ctx_sandboxed(home.path())
        .with_regent_home(regent.clone())
        .with_artifacts_dir(chat)
        .untrusted();
    for path in [
        ".regent/logs/regent.log",
        ".regent/attachments/x",
        ".regent/logs",
        ".regent/artifacts/report/a.pdf",
    ] {
        assert!(stranger.resolve(path).is_err(), "reached {path}");
    }
    assert!(
        stranger
            .resolve(".regent/artifacts/chat/inbox/a.jpg")
            .is_ok()
    );
    // Without an area of its own it reaches nothing in the home at all.
    let bare = ctx_sandboxed(home.path())
        .with_regent_home(regent)
        .untrusted();
    assert!(bare.resolve(".regent/artifacts/chat/a.md").is_err());
    assert!(bare.resolve("notes.md").is_ok());
}

/// Under a profile (`regent -p work`) the default home and every other
/// profile are still the owner's: their settings are one write away.
#[test]
fn every_regent_home_is_sealed_while_a_profile_is_active() {
    let user = tempfile::tempdir().unwrap();
    let work = user.path().join(".regent-profiles").join("work");
    std::fs::create_dir_all(work.join("artifacts")).unwrap();
    std::fs::create_dir_all(user.path().join(".regent")).unwrap();
    let ctx = ToolContext::new(user.path().to_path_buf(), Arc::new(DenyAll)).with_regent_home(work);
    for path in [
        ".regent/config.yaml",
        ".regent/.env",
        ".regent-profiles/home/config.yaml",
        ".regent-profiles/work/config.yaml",
    ] {
        assert!(ctx.resolve(path).is_err(), "reached {path}");
    }
    assert!(ctx.resolve(".regent-profiles/work/artifacts/a.pdf").is_ok());
    assert!(
        ctx.resolve("projects/app/main.rs").is_ok(),
        "the rest of ~ is ordinary"
    );
}

/// A UNC path is refused before anything canonicalizes it, which would dial
/// the server over SMB (critic M9); a local drive spelled verbatim still works.
#[test]
fn a_jailed_session_refuses_network_paths_before_touching_them() {
    let dir = tempfile::tempdir().unwrap();
    let jailed = ctx_sandboxed(dir.path());
    let untrusted = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll)).untrusted();
    for ctx in [&jailed, &untrusted] {
        for path in [
            r"\\regent-test.invalid\share\clip.mp4",
            "//regent-test.invalid/share/clip.mp4",
            r"\\?\UNC\regent-test.invalid\share\clip.mp4",
            r"\\.\pipe\regent-test",
        ] {
            let why = ctx.resolve(path).unwrap_err().to_string();
            assert!(why.contains("network or device path"), "{path}: {why}");
        }
    }
    if cfg!(windows) {
        let local = format!(r"\\?\{}", dir.path().join("a.txt").display());
        assert!(jailed.resolve(&local).is_ok(), "{local}");
    }
}
