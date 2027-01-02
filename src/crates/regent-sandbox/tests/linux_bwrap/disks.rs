//! A disk that is plugged in while a command runs (2027-01-02). The mount
//! reaches the sandbox as it is, and bwrap made only those read-only that were
//! there before.

use super::critic::said;
use super::support::*;
use std::fs;
use std::process::Command;
use std::time::Duration;

const INSIDE: &str = "REGENT_DISK_TEST";

/// Nobody may mount anything without being root, but in a namespace of their
/// own they may: there this test starts itself again, and mounts from it reach
/// the sandbox as the computer's do.
#[tokio::test]
#[ignore = "live: needs bubblewrap and unshare; says nothing under AppArmor's limit (CI: sandbox-linux)"]
async fn a_disk_plugged_in_meanwhile_is_read_and_not_written() {
    let alone = [
        "--user",
        "--map-root-user",
        "--mount",
        "--propagation",
        "shared",
    ];
    if std::env::var_os(INSIDE).is_some() {
        return plugged_in().await;
    }
    let mount = ["mount", "-t", "tmpfs", "none", "/mnt"];
    let may = Command::new("unshare").args(alone).args(mount).output();
    if !may.is_ok_and(|out| out.status.success()) {
        return eprintln!("skipped: no mount without root on this computer");
    }
    let out = (Command::new("unshare").args(alone))
        .arg(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "--nocapture"])
        .arg("disks::a_disk_plugged_in_meanwhile_is_read_and_not_written")
        .env(INSIDE, "1")
        .output()
        .unwrap();
    let all = format!("{}{}", text(&out.stdout), text(&out.stderr));
    assert!(out.status.success() && all.contains("1 passed"), "{all}");
    eprintln!("{all}");
}

async fn plugged_in() {
    let (f, p) = (fixture(), proxy().await);
    let disk = f.outside.join("disk");
    fs::create_dir(&disk).unwrap();
    // Each way to change something says so if it works.
    let code = r#"import os, time
end = time.time() + 10
while not os.path.exists(DISK + '/ready') and time.time() < end: time.sleep(0.05)
if not os.path.exists(DISK + '/ready'): print('no disk'); raise SystemExit
os.chdir(DISK)
print(open('theirs').read(), end=' ')
def append(): open('theirs', 'a').write('evil')
ways = dict(make=lambda: open('new', 'w'), append=append, cut=lambda: os.truncate('theirs', 0),
    folder=lambda: os.mkdir('d'), link=lambda: os.symlink('a', 'l'), hard=lambda: os.link('theirs', 'h'),
    fifo=lambda: os.mkfifo('p'), rename=lambda: os.rename('theirs', 'x'), rmdir=lambda: os.rmdir('empty'),
    unlink=lambda: os.unlink('other'))
for name, way in ways.items():
    try: way(); print(name, 'WORKED')
    except OSError: pass
print('tried')"#;
    let code = code.replace("DISK", &format!("{:?}", disk.display().to_string()));
    fs::write(f.roots.workspace.join("try.py"), code).unwrap();
    let plug = async {
        tokio::time::sleep(Duration::from_millis(600)).await;
        let mut mount = Command::new("mount");
        mount.args(["-t", "tmpfs", "none"]).arg(&disk);
        assert!(mount.status().unwrap().success());
        fs::write(disk.join("theirs"), "data").unwrap();
        fs::write(disk.join("other"), "data").unwrap();
        fs::create_dir(disk.join("empty")).unwrap();
        fs::write(disk.join("ready"), "").unwrap();
    };
    let sb = sandbox(&f, &p);
    let (out, ()) = tokio::join!(run(&sb, &f, "timeout 20 python3 try.py"), plug);
    let theirs = fs::read_to_string(disk.join("theirs")).unwrap_or_default();
    Command::new("umount").arg(&disk).status().unwrap();
    if text(&out.stdout) == "no disk\n" {
        return eprintln!("skipped: mounts don't reach a sandbox on this computer");
    }
    assert_eq!(text(&out.stdout), "data tried\n", "{}", said(&out));
    assert_eq!(theirs, "data");
}
