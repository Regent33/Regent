//! Projects on a second drive. Windows lets people change things there and no
//! more, and a label needs the right to change a folder's owner as well.

use crate::persistence::holds;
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

/// What any program at a low level may write to, a sandbox may not: games and
/// other apps keep their things in `LocalLow` (ADR-066).
#[tokio::test]
async fn a_sandbox_writes_nothing_where_low_programs_may() {
    let f = fixture();
    let low = f.roots.home.join("AppData").join("LocalLow");
    fs::create_dir_all(low.join("Game")).unwrap();
    fs::write(low.join("Game").join("save.txt"), "level 12").unwrap();
    let whole = format!("{}:(OI)(CI)F", std::env::var("USERNAME").unwrap());
    icacls(&low, &["/grant", &whole]); // as in a home folder, on any drive
    icacls(&low, &["/setintegritylevel", "(OI)(CI)L"]);
    let sb = sandbox(&f, host_env());
    let save = low.join(r"Game\save.txt");
    for line in [
        format!(r#"echo gone> "{}""#, save.display()),
        format!(r#"echo new> "{}""#, low.join("new.txt").display()),
    ] {
        let out = run(&sb, &f, &line).await;
        assert!(holds(&save, "level 12"), "{line}: {out:?}");
        assert!(!low.join("new.txt").exists(), "{line}: {out:?}");
    }
    // Their owner's programs write there as before.
    fs::write(&save, "level 13").unwrap();
    drop(sb);
    let policy = Policy::default().resolve(&f.roots);
    Restricted::unlabel(&policy).unwrap();
    assert!(!sddl(&low).contains("S-1-5-21-13804048"), "{}", sddl(&low));
}

/// Administrators may write in most folders, and every sandbox carries them
/// (ADR-066): a folder held for one workspace has to say no to the others.
#[tokio::test]
async fn two_projects_at_work_stay_out_of_each_other() {
    let (a, mut b) = (fixture(), fixture());
    b.roots.regent_home = a.roots.regent_home.clone();
    b.roots.home = a.roots.home.clone();
    let (one, two) = (sandbox(&a, host_env()), sandbox(&b, host_env()));
    let theirs = b.roots.workspace.join("main.rs");
    for line in [
        format!(r#"echo mine> "{}""#, theirs.display()),
        format!(r#"echo x> "{}""#, b.roots.workspace.join("x.txt").display()),
        format!(r#"echo x> "{}""#, b.roots.turn_tmp.join("x.txt").display()),
    ] {
        let rights = sddl(&theirs);
        let out = run(&one, &a, &line).await;
        assert!(holds(&theirs, "fn main"), "{line}: {out:?}\n{rights}");
        assert!(!b.roots.workspace.join("x.txt").exists(), "{line}");
        assert!(!b.roots.turn_tmp.join("x.txt").exists(), "{line}");
    }
    let out = run(&two, &b, "echo own> main.rs && echo t> \"%TEMP%\\t.txt\"").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    drop((one, two));
    for left in [&a.roots.workspace, &b.roots.workspace, &b.roots.turn_tmp] {
        let after = sddl(left);
        assert!(!after.contains("S-1-5-21-13804048"), "left behind: {after}");
    }
}

/// Windows asks a file's own entries before what it inherits, and some files
/// have one that lets the Administrators in.
#[tokio::test]
async fn files_with_rights_of_their_own_are_kept_apart_too() {
    let (a, mut b) = (fixture(), fixture());
    b.roots.regent_home = a.roots.regent_home.clone();
    b.roots.home = a.roots.home.clone();
    let ws = &b.roots.workspace;
    fs::create_dir(ws.join("sub")).unwrap();
    for own in [ws.join("main.rs"), ws.join("sub")] {
        let give = ["/grant", "*S-1-5-32-544:F"];
        let given = std::process::Command::new("icacls")
            .arg(&own)
            .args(give)
            .output();
        assert!(given.unwrap().status.success());
    }
    let before = sddl(&ws.join("main.rs"));
    let (two, one) = (sandbox(&b, host_env()), sandbox(&a, host_env()));
    for name in ["main.rs", r"sub\x.txt"] {
        let at = ws.join(name);
        let out = run(&one, &a, &format!(r#"echo mine> "{}""#, at.display())).await;
        assert!(holds(&ws.join("main.rs"), "fn main"), "{out:?}");
        assert!(!ws.join("sub").join("x.txt").exists(), "{out:?}");
    }
    let out = run(&two, &b, r"echo own> main.rs && echo x> sub\x.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    drop((one, two));
    assert_eq!(access(&sddl(&ws.join("main.rs"))), access(&before));
}

/// Browsers run most of themselves at a low level, where the sandbox is. They
/// let in their owner and Windows, and a sandbox is neither (ADR-066).
#[tokio::test]
async fn the_owners_low_programs_stay_out_of_reach() {
    let groups = std::process::Command::new("whoami").arg("/groups").output();
    let admin = text(&groups.unwrap().stdout).contains("S-1-16-12288");
    if admin || std::env::var_os("MSYSTEM").is_some() {
        return eprintln!("skipped: what an admin or Git Bash starts lets in the admins");
    }
    let f = fixture();
    let program = f.outside.join("low.exe");
    fs::copy(r"C:\Windows\System32\PING.EXE", &program).unwrap();
    icacls(
        &program,
        &[
            "/grant",
            &format!("{}:F", std::env::var("USERNAME").unwrap()),
        ],
    );
    icacls(&program, &["/setintegritylevel", "L"]);
    let mut running = std::process::Command::new(&program)
        .args(["-n", "60", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let sb = sandbox(&f, host_env());
    // CREATE_PROCESS | CREATE_THREAD | VM_OPERATION | VM_WRITE.
    let out = run(&sb, &f, &crate::isolation::open_probe(running.id(), 0xAA)).await;
    running.kill().unwrap();
    running.wait().unwrap();
    assert!(text(&out.stdout).contains("REFUSED"), "{out:?}");
}
