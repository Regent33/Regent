//! What a chat path link may do: which paths resolve, and which open.

use super::{hit, listed, resolve, runs, sealed};
use std::fs;
use std::path::Path;

fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"x").unwrap();
}

#[test]
fn network_and_device_paths_are_refused_before_any_stat() {
    for raw in [
        r"\\attacker\share\a.pdf",
        "//attacker/share/a.pdf",
        r"\\?\UNC\host\share\a.pdf",
        r"\\.\PhysicalDrive0",
        r"/\attacker/share/a.pdf",
        r"\/attacker/share/a.pdf",
        r"\??\UNC\attacker\share\a.pdf",
        "",
        "a\nb",
    ] {
        assert_eq!(resolve(raw, Some(r"C:\w"), None), None, "{raw:?}");
    }
}

/// Blind audit 2026-12-28: only the first two characters were looked at, and
/// the join made a network path of what came after them.
#[test]
fn a_network_path_inside_a_home_or_relative_path_is_refused() {
    let home = std::env::temp_dir();
    for raw in [
        r"~/\\attacker\share\a.png",
        r"~\\\attacker\share\a.png",
        "~///attacker/share/a.png",
        r"~/\\?\UNC\attacker\share\a.png",
        r"~/\\.\pipe\x",
        r"~/x/../\\attacker\share\a.png",
    ] {
        let got = resolve(raw, home.to_str(), Some(&home));
        assert!(got.is_none_or(|p| p.starts_with(&home)), "{raw}");
    }
    let theirs = Path::new(r"\\attacker\share");
    assert_eq!(resolve("~/a.png", None, Some(theirs)), None);
    assert_eq!(resolve("a.png", theirs.to_str(), None), None);
}

#[allow(dead_code)] // only the one rule is compared
#[path = "../../../../../crates/regent-kernel/src/paths.rs"]
mod kernel;

#[test]
fn a_path_is_theirs_exactly_when_the_engine_says_so() {
    for start in [
        "", "~/", "C:", "/", r"\", "//", r"\\", r"/\", r"\/", r"\\?\", r"\\.\", r"\??\", "//?/",
    ] {
        for rest in [
            "x", "C:", r"C:\x", "C:/x", r"UNC\h\s", "UNC/h/s", r"unc\h\s", "h/s/x", "é", "1:x",
        ] {
            let path = format!("{start}{rest}");
            let (ours, theirs) = (
                super::on_another_computer(&path),
                kernel::on_another_computer(&path),
            );
            assert_eq!(ours, theirs, "{path}");
        }
    }
}

#[test]
fn relative_paths_need_an_absolute_workspace() {
    let base = std::env::temp_dir();
    let got = resolve("out/./a.pdf", base.to_str(), None).unwrap();
    assert_eq!(got, base.join("out").join("a.pdf"));
    assert_eq!(resolve("out/a.pdf", None, None), None);
    assert_eq!(resolve("out/a.pdf", Some("relative/base"), None), None);
}

#[test]
fn home_paths_expand_and_parent_steps_fold() {
    let home = std::env::temp_dir();
    assert_eq!(
        resolve("~/x/y.txt", None, Some(&home)),
        Some(home.join("x").join("y.txt"))
    );
    assert_eq!(resolve("~/x.txt", None, None), None);
    let abs = home.join("a").join("..").join("b.txt");
    assert_eq!(
        resolve(abs.to_str().unwrap(), None, None),
        Some(home.join("b.txt"))
    );
}

#[cfg(windows)]
#[test]
fn a_verbatim_root_is_read_as_its_plain_path() {
    let got = resolve(r"src\a.ts", Some(r"\\?\C:\work\repo"), None).unwrap();
    assert_eq!(got, Path::new(r"C:\work\repo\src\a.ts"));
    assert_eq!(resolve(r"\x\y.txt", Some(r"C:\w"), None), None);
    assert_eq!(resolve(r"C:x.txt", Some(r"C:\w"), None), None);
}

#[test]
fn a_document_opens_and_a_missing_file_is_no_link() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("report.pdf");
    touch(&pdf);
    let found = hit(&pdf).unwrap();
    assert!(found.opens && !found.dir);
    assert_eq!(hit(&dir.path().join("missing.pdf")), None);
}

#[test]
fn a_folder_is_revealed_never_opened() {
    let dir = tempfile::tempdir().unwrap();
    let found = hit(dir.path()).unwrap();
    assert!(found.dir && !found.opens);
}

#[test]
fn programs_and_scripts_are_revealed_never_opened() {
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "setup.exe",
        "run.BAT",
        "x.ps1",
        "y.js",
        "z.lnk",
        "w.url",
        "s.vbs",
        "m.docm",
    ] {
        let file = dir.path().join(name);
        touch(&file);
        let meta = fs::metadata(&file).unwrap();
        assert!(runs(&file, &meta), "{name}");
        assert!(!hit(&file).unwrap().opens, "{name}");
    }
    let txt = dir.path().join("notes.txt");
    touch(&txt);
    assert!(!runs(&txt, &fs::metadata(&txt).unwrap()));
}

#[test]
fn pathext_names_count_whatever_their_case() {
    assert!(listed(".COM;.EXE;.BAT;.CMD;.VBS;.JS;.WS;.MSC;.CPL", "cpl"));
    assert!(listed(".COM; .Foo", "foo"));
    assert!(!listed(".COM;.EXE", "pdf"));
}

#[cfg(unix)]
#[test]
fn an_executable_bit_counts_as_a_program() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let tool = dir.path().join("tool");
    touch(&tool);
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!hit(&tool).unwrap().opens);
}

#[test]
fn regent_homes_are_sealed_except_what_tools_make() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join(".regent");
    for sealed_file in [".env", "state.db", "keys/openrouter.key"] {
        let file = home.join(sealed_file);
        touch(&file);
        assert!(sealed(&file), "{sealed_file}");
        assert!(!hit(&file).unwrap().opens, "{sealed_file}");
    }
    let made = home.join("artifacts").join("report").join("plan.pdf");
    touch(&made);
    assert!(!sealed(&made));
    assert!(hit(&made).unwrap().opens);
    // A project inside artifacts that carries its own `.regent` stays open:
    // the outermost home decides.
    assert!(!sealed(
        &home
            .join("artifacts")
            .join("p")
            .join(".regent")
            .join("x.md")
    ));
}

#[test]
fn every_profile_home_is_sealed_too() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join(".regent-profiles").join("work");
    assert!(sealed(&profile.join("config.yaml")));
    assert!(!sealed(&profile.join("logs").join("regent.log")));
    assert!(!sealed(&dir.path().join("elsewhere").join("config.yaml")));
}
