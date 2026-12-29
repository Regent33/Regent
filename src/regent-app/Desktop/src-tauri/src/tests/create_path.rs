//! `resolve`: which file a `regent-create` request may read. Every way a
//! project's page (or anything else) could climb out of its folder is refused.

use super::{resolve, Refusal};
use std::path::{Path, PathBuf};

/// `home/artifacts/create/<slug>/...` with a page, an asset and a second project.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let create = home.path().join("artifacts/create");
    for slug in ["alpha", "beta"] {
        std::fs::create_dir_all(create.join(slug).join("assets")).unwrap();
        std::fs::write(
            create.join(slug).join("index.html"),
            format!("<p>{slug}</p>"),
        )
        .unwrap();
        std::fs::write(create.join(slug).join("assets/logo.png"), [1u8, 2]).unwrap();
    }
    std::fs::write(home.path().join("secret.txt"), "outside everything").unwrap();
    std::fs::write(
        home.path().join("artifacts/create/top.txt"),
        "beside the projects",
    )
    .unwrap();
    home
}

fn ok(home: &Path, uri_path: &str) -> PathBuf {
    resolve(home, uri_path)
        .map(|(_, file)| file)
        .unwrap_or_else(|e| panic!("{uri_path}: {e:?}"))
}

#[test]
fn a_file_inside_the_project_resolves() {
    let h = home();
    assert!(
        ok(h.path(), "/alpha/index.html").ends_with("alpha/index.html")
            || ok(h.path(), "/alpha/index.html").ends_with(r"alpha\index.html")
    );
    assert!(ok(h.path(), "/alpha/assets/logo.png").is_file());
    // The bare project, or its folder, is the page.
    assert!(ok(h.path(), "/alpha/").ends_with("index.html"));
    assert!(ok(h.path(), "/alpha").ends_with("index.html"));
    // A space and a non-ASCII name arrive percent-encoded.
    std::fs::write(h.path().join("artifacts/create/alpha/my pic é.png"), [0u8]).unwrap();
    assert!(ok(h.path(), "/alpha/my%20pic%20%C3%A9.png").is_file());
}

#[test]
fn dotdot_is_refused() {
    let h = home();
    for p in [
        "/alpha/../beta/index.html",
        "/alpha/assets/../../beta/index.html",
        "/alpha/../../../secret.txt",
        "/../secret.txt",
        "/alpha/./index.html",
        "/alpha/assets/..",
    ] {
        assert_eq!(resolve(h.path(), p), Err(Refusal::Forbidden), "{p}");
    }
}

#[test]
fn percent_encoded_dotdot_is_refused() {
    let h = home();
    for p in [
        "/alpha/%2e%2e/beta/index.html",
        "/alpha/%2E%2E/%2E%2E/secret.txt",
        "/alpha/..%2fbeta/index.html",
        "/alpha%2f..%2fbeta/index.html",
        "/alpha/%252e%252e/beta/index.html", // double-encoded: stays a literal name, not found
        "/alpha/..%5cbeta%5cindex.html",
        "/alpha/%00index.html",
        "/alpha/%zz",
    ] {
        let got = resolve(h.path(), p);
        assert!(
            matches!(got, Err(Refusal::Forbidden | Refusal::NotFound)),
            "{p}: {got:?}"
        );
    }
    // The ones that decode to a climb are refused outright, not merely missing.
    assert_eq!(
        resolve(h.path(), "/alpha/%2e%2e/beta/index.html"),
        Err(Refusal::Forbidden)
    );
    assert_eq!(
        resolve(h.path(), "/alpha/..%2fbeta/index.html"),
        Err(Refusal::Forbidden)
    );
    assert_eq!(
        resolve(h.path(), "/alpha%2f..%2fbeta/index.html"),
        Err(Refusal::Forbidden)
    );
}

#[test]
fn absolute_and_drive_paths_are_refused() {
    let h = home();
    for p in [
        "/alpha//etc/passwd",
        "/alpha/C:/Windows/win.ini",
        "/alpha/C%3a/Windows/win.ini",
        "/alpha/\\\\server\\share\\x",
        "//alpha/index.html",
        "/alpha/index.html:stream",
    ] {
        assert_eq!(resolve(h.path(), p), Err(Refusal::Forbidden), "{p}");
    }
}

#[test]
fn a_slug_that_is_not_a_slug_is_refused_and_a_missing_one_is_not_found() {
    let h = home();
    for p in [
        "/",
        "",
        "/Alpha/index.html",
        "/al pha/index.html",
        "/a_b/index.html",
        "/create/index.html",
    ] {
        assert!(resolve(h.path(), p).is_err(), "{p}");
    }
    assert_eq!(
        resolve(h.path(), "/nope/index.html"),
        Err(Refusal::NotFound)
    );
    assert_eq!(
        resolve(h.path(), "/alpha/missing.png"),
        Err(Refusal::NotFound)
    );
    // A folder is not a file.
    assert_eq!(resolve(h.path(), "/alpha/assets"), Err(Refusal::NotFound));
    assert_eq!(
        resolve(h.path(), &format!("/{}/index.html", "a".repeat(49))),
        Err(Refusal::Forbidden)
    );
}

/// Makes `link` point at `target`: a symbolic link, or on Windows (where that
/// needs a privilege) a junction. `false` when this machine allows neither.
pub(crate) fn link(link: &Path, target: &Path, dir: bool) -> bool {
    #[cfg(unix)]
    {
        let _ = dir;
        std::os::unix::fs::symlink(target, link).is_ok()
    }
    #[cfg(windows)]
    {
        let made = if dir {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        };
        if made.is_ok() {
            return true;
        }
        dir && std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .is_ok_and(|o| o.status.success())
    }
}

#[test]
fn a_symlink_out_is_refused() {
    let h = home();
    let project = h.path().join("artifacts/create/alpha");
    let outside = h.path().join("secret.txt");
    // A file link out of the project, and a folder link out of it.
    let file_ok = link(&project.join("leak.txt"), &outside, false);
    let dir_ok = link(&project.join("leakdir"), h.path(), true);
    if !file_ok && !dir_ok {
        eprintln!("skipped: this machine cannot make symbolic links or junctions");
        return;
    }
    if file_ok {
        assert_eq!(
            resolve(h.path(), "/alpha/leak.txt"),
            Err(Refusal::Forbidden)
        );
    }
    if dir_ok {
        assert_eq!(
            resolve(h.path(), "/alpha/leakdir/secret.txt"),
            Err(Refusal::Forbidden)
        );
    }
}

/// Critic M4: a project folder that is itself a link or junction is refused,
/// whether it leads out of the store or into another project.
#[test]
fn a_project_folder_that_is_itself_a_link_is_refused() {
    let h = home();
    let store = h.path().join("artifacts/create");
    let outside = h.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("index.html"), "<p>not a project</p>").unwrap();
    let out_ok = link(&store.join("leak"), &outside, true);
    let twin_ok = link(&store.join("twin"), &store.join("beta"), true);
    if !out_ok && !twin_ok {
        eprintln!("skipped: this machine cannot make symbolic links or junctions");
        return;
    }
    for (made, uri) in [(out_ok, "/leak/index.html"), (twin_ok, "/twin/index.html")] {
        if made {
            assert_eq!(resolve(h.path(), uri), Err(Refusal::Forbidden), "{uri}");
        }
    }
    // The project's own name comes back with its file, for its page policy.
    let (slug, _) = resolve(h.path(), "/alpha/assets/logo.png").unwrap();
    assert_eq!(slug, "alpha");
}

#[test]
fn another_projects_file_is_refused() {
    let h = home();
    let alpha = h.path().join("artifacts/create/alpha");
    let beta = h.path().join("artifacts/create/beta");
    // Its own name works; reaching beta through alpha does not.
    assert!(resolve(h.path(), "/beta/index.html").is_ok());
    assert_eq!(
        resolve(h.path(), "/alpha/../beta/index.html"),
        Err(Refusal::Forbidden)
    );
    // Nor through a link inside alpha that leads into beta.
    if link(&alpha.join("sibling"), &beta, true) {
        assert_eq!(
            resolve(h.path(), "/alpha/sibling/index.html"),
            Err(Refusal::Forbidden)
        );
    } else {
        eprintln!("skipped the link half: no symbolic links or junctions here");
    }
    // The folder that holds the projects is not a project.
    assert!(resolve(h.path(), "/top.txt").is_err());
}
