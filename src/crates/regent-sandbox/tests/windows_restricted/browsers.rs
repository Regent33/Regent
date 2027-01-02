//! What the sandbox closes must never keep the owner's own programs from
//! working. Browsers, and apps made like them, run most of themselves at low
//! integrity, where the sandbox is: closed to the one is closed to the other.

use crate::support::*;
use regent_sandbox::{Policy, Restricted};
use std::fs;
use std::path::{Path, PathBuf};

fn put(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// As the versions before 2027-01-01 left these folders: closed as a whole.
fn closed_whole(f: &Fixture, folders: &[PathBuf]) {
    let before = Policy {
        deny_read: folders.to_vec(),
        ..Policy::default()
    };
    drop(Restricted::new(&before.resolve(&f.roots), proxy(), host_env()).unwrap());
    for folder in folders {
        assert!(sddl(folder).contains("NWNR;;;ME"), "{}", folder.display());
    }
}

/// Brave crashed at the start once a sandbox had run: its whole folder was
/// closed, and its GPU process, at low integrity like a sandbox, couldn't read
/// its own program (the owner's PC, 2027-01-01). That mark is on many computers
/// now, and has to go from there without the profile being open.
#[tokio::test]
async fn a_browser_reads_its_program_again_and_its_profile_stays_closed() {
    let f = fixture();
    let local = f.roots.home.join("AppData").join("Local");
    let brave = local.join("BraveSoftware");
    let browsers = [
        brave.join("Brave-Browser"),
        brave.join("Brave-Origin"),
        local.join("Google").join("Chrome"),
        local.join("Chromium"),
        local.join("Vivaldi"),
    ];
    for browser in &browsers {
        for (rel, body) in [
            (r"Application\1.0\program.dll", "program-ok"),
            (r"User Data\Default\Login Data", "leak-login"),
        ] {
            let p = browser.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, body).unwrap();
        }
    }
    let whole = [
        brave.clone(),
        browsers[2].clone(),
        browsers[3].clone(),
        browsers[4].clone(),
    ];
    closed_whole(&f, &whole);

    let sb = sandbox(&f, host_env());
    for browser in &browsers {
        let show = |rel: &str| format!(r#"type "{}""#, browser.join(rel).display());
        let program = run(&sb, &f, &show(r"Application\1.0\program.dll")).await;
        assert!(text(&program.stdout).contains("program-ok"), "{program:?}");
        let logins = run(&sb, &f, &show(r"User Data\Default\Login Data")).await;
        assert!(
            !text(&logins.stdout).contains("leak"),
            "{}",
            browser.display()
        );
        let profile = sddl(&browser.join("User Data"));
        assert!(
            profile.contains("(ML;OICI;NWNR;;;ME)"),
            "its own mark: {profile}"
        );
    }
    for folder in &whole {
        assert!(!sddl(folder).contains("NWNR"), "{}", folder.display());
    }
}

/// Somebody who closes a whole browser folder themselves keeps it closed.
#[tokio::test]
async fn a_folder_the_owner_closed_stays_closed() {
    let f = fixture();
    let chrome = (f.roots.home.join("AppData").join("Local"))
        .join("Google")
        .join("Chrome");
    fs::create_dir_all(chrome.join("Application")).unwrap();
    let program = chrome.join("Application").join("program.dll");
    fs::write(&program, "leak-program").unwrap();
    let policy = Policy {
        deny_read: vec![chrome],
        ..Policy::default()
    };
    let sb = Restricted::new(&policy.resolve(&f.roots), proxy(), host_env()).unwrap();
    let out = run(&sb, &f, &format!(r#"type "{}""#, program.display())).await;
    assert!(!text(&out.stdout).contains("leak"), "{out:?}");
}

/// Netflix and dictation stop without these, and they lie in the profiles'
/// folder. An extension may bring a program too: that is no part of the browser.
#[tokio::test]
async fn parts_of_a_browser_in_its_profiles_folder_stay_usable() {
    let f = fixture();
    let edge = f.roots.home.join(r"AppData\Local\Microsoft\Edge");
    let data = edge.join("User Data");
    let widevine = r"WidevineCdm\4.10\_platform_specific\win_x64\widevinecdm.dll";
    let open = [widevine, r"Speech Recognition\1.15\speech.dll"];
    let closed = [
        "Local State",
        r"Default\Cookies",
        r"Default\Extensions\abc\1.0\helper.dll",
        r"Work\Preferences",
        r"Snapshots\1.0\Default\Login Data",
        r"Snapshots\1.0\helper.dll",
        r"Crashpad\reports\one.dmp",
    ];
    for rel in open {
        put(&data.join(rel), "part-ok");
    }
    for rel in closed
        .iter()
        .chain(&[r"Default\Preferences", r"Work\helper.dll"])
    {
        put(&data.join(rel), "leak-own");
    }
    closed_whole(&f, &[edge]);
    let sb = sandbox(&f, host_env());
    let show = |rel: &str| format!(r#"type "{}""#, data.join(rel).display());
    for rel in open {
        let out = run(&sb, &f, &show(rel)).await;
        assert!(text(&out.stdout).contains("part-ok"), "{rel}: {out:?}");
    }
    for rel in closed {
        let out = run(&sb, &f, &show(rel)).await;
        assert!(!text(&out.stdout).contains("leak"), "read {rel}");
    }
    // A newer one that the browser fetches later is usable as well.
    let newer = widevine.replace("4.10", "4.11");
    put(&data.join(&newer), "part-ok");
    let out = run(&sb, &f, &show(&newer)).await;
    assert!(text(&out.stdout).contains("part-ok"), "{out:?}");
}

/// The thing itself: a browser installed for one person, as Brave was, starts
/// after a sandbox has run. Where Chrome is on the computer (GitHub's).
#[tokio::test]
#[ignore = "copies and starts a whole browser, which slows the others down: run alone"]
async fn a_real_browser_still_starts() {
    let installed = Path::new(r"C:\Program Files\Google\Chrome\Application");
    if !installed.join("chrome.exe").exists() {
        return;
    }
    let f = fixture();
    let own = f.roots.home.join(r"AppData\Local\Google\Chrome");
    let program = own.join("Application");
    let copied = std::process::Command::new("robocopy")
        .arg(installed)
        .arg(&program)
        .args(["/E", "/MT:16", "/NFL", "/NDL", "/NJH", "/NJS"])
        .output()
        .unwrap();
    assert!(
        copied.status.code().is_some_and(|code| code < 8),
        "{copied:?}"
    );
    let starts = || {
        let mut chrome = std::process::Command::new(program.join("chrome.exe"));
        let profile = format!("--user-data-dir={}", own.join("User Data").display());
        let page = "data:text/html,<script>document.title='it-'+'runs'</script>";
        let out = chrome
            .args([
                "--headless=new",
                "--no-first-run",
                "--timeout=20000",
                "--dump-dom",
            ])
            .args([&profile, page])
            .output()
            .unwrap();
        text(&out.stdout).contains("<title>it-runs</title>")
    };
    assert!(starts(), "it must start before anything was closed");
    closed_whole(&f, std::slice::from_ref(&own));
    assert!(
        !starts(),
        "closed as a whole it can't: else this proves nothing"
    );

    let sb = sandbox(&f, host_env());
    run(&sb, &f, "echo one command").await;
    assert!(starts(), "it starts again, also while the sandbox is there");
    let state = own.join("User Data").join("Local State");
    assert!(state.exists(), "a real profile");
    let out = run(&sb, &f, &format!(r#"type "{}""#, state.display())).await;
    assert_ne!(out.code, Some(0), "and its profile is closed: {out:?}");
}
