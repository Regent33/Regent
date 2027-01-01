//! Projects on a second drive. Windows lets people change things there and no
//! more, and a label needs the right to change a folder's owner as well.

use crate::support::*;
use regent_sandbox::{Policy, Restricted};
use std::fs;
use std::path::{Path, PathBuf};

fn icacls(folder: &Path, args: &[&str]) {
    let out = std::process::Command::new("icacls")
        .arg(folder)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
}

/// What a second drive gives: everybody signed in may "modify", and only
/// Windows itself has everything.
const SECOND_DRIVE: [&str; 4] = [
    "/inheritance:r",
    "/grant",
    "*S-1-5-11:(OI)(CI)M",
    "*S-1-5-18:(OI)(CI)F",
];

/// On the owner's drive D: no command ran in any project (2027-01-01).
#[tokio::test]
async fn a_project_on_a_second_drive_gets_its_sandbox() {
    let mut f = fixture();
    let project = f.dir().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("old.txt"), "before").unwrap();
    fs::write(project.join("closed.txt"), "leak-closed").unwrap();
    icacls(&project, &SECOND_DRIVE);
    f.roots.workspace = project.clone();
    let policy = Policy {
        deny_read: vec![project.join("closed.txt")],
        ..Policy::default()
    };
    let sb = Restricted::new(&policy.resolve(&f.roots), proxy(), host_env()).unwrap();
    let out = run(&sb, &f, "echo after> old.txt && echo made> new.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    let old = fs::read_to_string(project.join("old.txt")).unwrap();
    assert!(old.contains("after"), "{old}");
    let out = run(&sb, &f, "type closed.txt").await;
    assert!(!text(&out.stdout).contains("leak"), "{out:?}");
    drop(sb);
    let after = sddl(&project);
    assert!(!after.contains(";;;LW)"), "let go again: {after}");
}

/// After Windows was installed anew, the old account still owns the folders on
/// the other drives. Regent can't change that, but has to say what does. Only
/// an administrator can make such a folder: GitHub's workflow does, and runs
/// this as somebody else.
#[test]
fn a_folder_of_another_account_says_what_helps() {
    let Some(project) = std::env::var_os("REGENT_TEST_FOREIGN").map(PathBuf::from) else {
        return;
    };
    let mut f = fixture();
    f.roots.workspace = project.clone();
    let policy = Policy::default().resolve(&f.roots);
    let why = Restricted::new(&policy, proxy(), host_env())
        .err()
        .expect("its rights can't be changed")
        .to_string();
    let helps = format!(r#"icacls "{}" /grant "#, project.display());
    assert!(why.contains(&helps), "{why}");
}
