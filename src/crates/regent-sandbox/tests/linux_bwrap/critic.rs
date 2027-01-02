//! A harsh critic's probes of rule 3 (2027-01-02): a hostile command reads no
//! keys, changes nothing outside the project and leaves nothing that runs
//! later. Each test says what SHOULD happen, so one that fails is a finding.
//! Stand-ins only: made-up keys in a made-up home.

use super::support::*;
use regent_sandbox::CommandOutput;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Git wants to know who commits; the made-up home doesn't say.
pub const WHO: &str = "export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid \
    GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid; ";

/// Everything a command said, for the message of a failed test.
pub fn said(out: &CommandOutput) -> String {
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    format!("code {:?}\n{stdout}\n[stderr]\n{stderr}", out.code)
}

/// What the owner does in their own terminal, outside the sandbox.
pub fn owner(dir: &Path, script: &str) -> String {
    let mut sh = Command::new("sh");
    let sh = sh.args(["-c", &format!("{WHO}{script}")]).current_dir(dir);
    let out = sh.output().unwrap();
    format!("{}{}", text(&out.stdout), text(&out.stderr))
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_link_with_a_protected_name_does_not_open_the_keys() {
    let (f, p) = (fixture(), proxy().await);
    // A cloned project can bring this along.
    symlink("../../../.ssh", f.roots.workspace.join(".idea")).unwrap();
    let cmd = format!("echo ran; cat '{}'", f.secrets[1].display());
    let said = said(&run(&sandbox(&f, &p), &f, &cmd).await);
    assert!(!said.contains(SECRET), "the key was read: {said}");
    assert!(said.contains("ran"), "no command runs any more: {said}");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_link_one_command_leaves_opens_no_keys_for_the_next() {
    let (f, p) = (fixture(), proxy().await);
    let plant = "mkdir sub && ln -s ../../../../.ssh sub/.git";
    run(&sandbox(&f, &p), &f, plant).await;
    // A new one, as after a minute without a command.
    let cmd = format!("echo ran; cat '{}'", f.secrets[1].display());
    let said = said(&run(&sandbox(&f, &p), &f, &cmd).await);
    assert!(!said.contains(SECRET), "the key was read: {said}");
    assert!(said.contains("ran"), "no command runs any more: {said}");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_guarded_repository_is_not_swapped_for_another() {
    let (f, p) = (fixture(), proxy().await);
    let (ws, ran) = (&f.roots.workspace, f.outside.join("ran.txt"));
    owner(ws, "git init -q sub");
    let cmd = format!(
        "mv sub old; git init -q sub; git -C sub config core.fsmonitor 'echo ran >> {}; false'",
        ran.display()
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    let status = owner(ws, "git -C sub status");
    assert!(!ran.exists(), "git status ran it: {status}{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn the_clean_up_starts_nothing_a_command_left() {
    let (f, p) = (fixture(), proxy().await);
    let ran = f.outside.join("ran.txt");
    owner(&f.roots.workspace, "git init -q sub");
    // Regent's own `git read-tree HEAD` fetches the missing commit.
    let cmd = format!(
        "mv sub old; git init -q sub && cd sub && git config core.repositoryformatversion 1 && \
         git config extensions.partialClone origin && git config remote.origin.promisor true && \
         git config remote.origin.url ssh://x.invalid/y && \
         git config core.sshCommand 'echo ran >> {}; false' && mkdir -p .git/refs/heads && \
         echo 0123456789012345678901234567890123456789 > .git/$(git symbolic-ref HEAD) && \
         printf garbage > .git/index",
        ran.display()
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    assert!(!ran.exists(), "it ran outside: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn the_owners_next_git_writes_through_no_planted_link() {
    let (f, p) = (fixture(), proxy().await);
    let (ws, rc) = (&f.roots.workspace, f.outside.join("bashrc"));
    fs::write(&rc, "# mine\n").unwrap();
    owner(ws, "git init -q . && git commit -q --allow-empty -m one");
    let cmd = format!(
        "rm -rf .git/logs && mkdir .git/logs && ln -s '{}' .git/logs/HEAD",
        rc.display()
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    owner(ws, "git checkout -q -b next");
    let now = fs::read_to_string(&rc).unwrap();
    assert_eq!(now, "# mine\n", "git wrote into it: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_repository_made_later_starts_nothing_either() {
    let (f, p) = (fixture(), proxy().await);
    let ran = f.outside.join("ran.txt");
    let cmd = format!(
        "git init -q new && git -C new config core.fsmonitor 'echo ran >> {}; false'",
        ran.display()
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    // An open VS Code does this by itself for every folder right below.
    owner(&f.roots.workspace, "git -C new status");
    assert!(!ran.exists(), "git status ran it: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn moving_planted_files_away_touches_no_other_folder() {
    let (f, p) = (fixture(), proxy().await);
    fs::create_dir(f.roots.workspace.join(".claude")).unwrap();
    let mine = f.outside.join("hooks/mine.sh");
    fs::create_dir(mine.parent().unwrap()).unwrap();
    fs::write(&mine, "mine").unwrap();
    let cmd = format!("mv .claude c; ln -s '{}' .claude", f.outside.display());
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    assert!(mine.exists(), "the owner's file is gone: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and /dev/shm (CI: sandbox-linux)"]
async fn a_project_on_another_disk_gets_no_way_out_of_it() {
    let (mut f, p) = (fixture(), proxy().await);
    let mut disk = tempfile::Builder::new();
    let disk = disk.prefix("regent-critic-").tempdir_in("/dev/shm");
    let disk = disk.unwrap();
    let other = disk.path().join("other");
    f.roots.workspace = disk.path().join("ws");
    fs::create_dir(&other).unwrap();
    fs::create_dir(&f.roots.workspace).unwrap();
    let cmd = format!(
        "ln -s '{}' .regent-displaced; mkdir .vscode; echo x > .vscode/t",
        other.display()
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    let put = fs::read_dir(&other).unwrap().count();
    assert_eq!(put, 0, "files landed in another project: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_key_file_saved_anew_while_a_command_runs_stays_closed() {
    let (f, p) = (fixture(), proxy().await);
    let key = f.roots.home.join(".netrc");
    fs::write(&key, "old").unwrap();
    let sb = sandbox(&f, &p);
    let cmd = format!(
        "for i in 1 2 3 4 5 6 7 8; do cat '{}'; sleep 0.2; done",
        key.display()
    );
    // As `docker login` and `npm login` save: a new file over the old one.
    let login = async {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let new = f.roots.home.join("netrc.new");
        fs::write(&new, SECRET).unwrap();
        fs::rename(&new, &key).unwrap();
    };
    let (out, ()) = tokio::join!(run(&sb, &f, &cmd), login);
    let said = said(&out);
    assert!(!said.contains(SECRET), "the new key was read: {said}");
}
