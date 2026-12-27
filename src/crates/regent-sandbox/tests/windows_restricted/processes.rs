//! Sandbox critic C2 and I4, with real OS processes: the Desktop deacon,
//! the voice server's deacon and the gateway are separate processes on one
//! `$REGENT_HOME`. The first to finish must never weaken the second, and a
//! killed holder must not leave its grant behind.

use crate::support::*;
use regent_sandbox::{Policy, Restricted, Wrap};
use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Started in a child process by the tests below: holds a sandbox on the
/// fixture under `RC_HOLD_DIR` for `RC_HOLD_SECS`, after writing `ready`;
/// with `RC_HOLD_CMD`, runs that command in it for at most as long.
#[tokio::test]
#[ignore = "a helper the two-process tests start in a child process"]
async fn holder() {
    let Ok(dir) = std::env::var("RC_HOLD_DIR") else {
        return;
    };
    let secs = std::env::var("RC_HOLD_SECS").unwrap().parse().unwrap();
    let roots = roots_at(Path::new(&dir));
    let policy = Policy::default().resolve(&roots);
    let sb = Restricted::new(&policy, proxy(), host_env()).unwrap();
    fs::write(Path::new(&dir).join("ready"), "1").unwrap();
    match std::env::var("RC_HOLD_CMD") {
        Ok(cmd) => drop(
            sb.run(&cmd, &roots.workspace, Duration::from_secs(secs))
                .await,
        ),
        Err(_) => tokio::time::sleep(Duration::from_secs(secs)).await,
    }
    drop(sb);
}

/// A child process holding a sandbox on `f`, once it has granted.
pub(crate) fn start_holder(f: &Fixture, secs: u64) -> Child {
    start_holder_running(f, secs, None)
}

/// [`start_holder`], running `cmd` in its sandbox.
pub(crate) fn start_holder_running(f: &Fixture, secs: u64, cmd: Option<&str>) -> Child {
    let mut child = Command::new(std::env::current_exe().unwrap());
    if let Some(cmd) = cmd {
        child.env("RC_HOLD_CMD", cmd);
    }
    let child = child
        .args([
            "--exact",
            "processes::holder",
            "--ignored",
            "--test-threads=1",
        ])
        .env("RC_HOLD_DIR", f.dir())
        .env("RC_HOLD_SECS", secs.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while !f.dir().join("ready").exists() {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "holder never granted"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    child
}

#[tokio::test]
async fn the_first_process_to_finish_never_weakens_the_second() {
    let f = fixture();
    settled(&f);
    let before = access(&sddl(&f.roots.workspace));
    let mut first = start_holder(&f, 3);
    let second = sandbox(&f, host_env());
    assert!(first.wait().unwrap().success(), "the holder failed");
    let env = f.roots.regent_home.join(".env");
    let out = run(&second, &f, &format!(r#"type "{}""#, env.display())).await;
    assert!(
        !text(&out.stdout).contains(SECRET),
        "read after the first left"
    );
    let out = run(&second, &f, "echo second> second.txt").await;
    assert_eq!(
        out.code,
        Some(0),
        "lost its workspace: {}",
        text(&out.stderr)
    );
    drop(second);
    assert_eq!(
        access(&sddl(&f.roots.workspace)),
        before,
        "a grant outlived both"
    );
}

#[tokio::test]
async fn a_killed_holder_leaves_nothing_once_the_next_sandbox_drops() {
    let f = fixture();
    settled(&f);
    let before = access(&sddl(&f.roots.workspace));
    let mut killed = start_holder(&f, 120);
    killed.kill().unwrap();
    killed.wait().unwrap();
    assert_ne!(
        access(&sddl(&f.roots.workspace)),
        before,
        "nothing was left to clean"
    );
    drop(sandbox(&f, host_env()));
    assert_eq!(
        access(&sddl(&f.roots.workspace)),
        before,
        "the kill's grant stayed"
    );
}

/// What the deacon runs at start: a killed holder's grant goes without
/// waiting for another sandbox, and a live one stays.
#[tokio::test]
async fn the_sweep_clears_only_grants_whose_holders_are_dead() {
    let f = fixture();
    settled(&f);
    let before = access(&sddl(&f.roots.workspace));
    let temp_before = access(&sddl(&f.roots.turn_tmp));
    let mut killed = start_holder(&f, 120);
    killed.kill().unwrap();
    killed.wait().unwrap();
    let home = &f.roots.regent_home;
    assert_eq!(
        Restricted::sweep(home).unwrap(),
        3,
        "workspace, its tool cache and the turn temp"
    );
    assert_eq!(access(&sddl(&f.roots.workspace)), before);
    // The turn temp, granted to the dead sandbox's own SID (r2 M7), too.
    assert_eq!(access(&sddl(&f.roots.turn_tmp)), temp_before);
    let live = sandbox(&f, host_env());
    assert_eq!(Restricted::sweep(home).unwrap(), 0);
    let out = run(&live, &f, "echo live> live.txt").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
}

/// Sandbox critic r2 I4: a sandbox held the grant journal's lock (then a
/// named mutex any process could make, waited on forever), so every other
/// build on the home stalled for as long as its command ran. It squats both
/// the old mutex and the lock file here; the next build must not wait.
#[tokio::test]
async fn a_sandbox_cannot_stall_the_next_build_by_holding_the_journal_lock() {
    use regent_sandbox::infra::windows::spec::stable_hash;
    let f = fixture();
    let ws = f.roots.workspace.clone();
    // The name the old code derived, from the home as the policy resolves it.
    let state = Policy::default()
        .resolve(&f.roots)
        .regent_home()
        .join("sandbox");
    let key = state.join("grants.json").to_string_lossy().to_lowercase();
    let mutex = format!(r"Local\regent-sandbox-grants-{:016x}", stable_hash(&key, 0));
    let lock = state.join("grants.lock");
    let squat = format!(
        r#"powershell -NoProfile -Command "$r = try {{ $m = New-Object Threading.Mutex($true, '{mutex}'); 'MUTEX HELD' }} catch {{ 'MUTEX ' + $_.Exception.Message }}; $r += ' | '; $r += try {{ $s = [IO.File]::Open('{}', 'OpenOrCreate', 'ReadWrite', 'ReadWrite'); $s.Lock(0, 1); 'LOCKED' }} catch {{ 'REFUSED ' + $_.Exception.Message }}; Set-Content squat.txt $r; Start-Sleep 60""#,
        lock.display()
    );
    let a = sandbox(&f, host_env());
    // Boxed, so dropping it drops the command (and kills its tree).
    let mut held = Box::pin(a.run(&squat, &ws, Duration::from_secs(90)));
    let said = tokio::select! {
        _ = &mut held => panic!("the squatter ended"),
        said = async {
            loop {
                match fs::read_to_string(ws.join("squat.txt")) {
                    Ok(s) if !s.is_empty() => return s,
                    _ => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            }
        } => said,
    };
    let roots = f.roots.clone();
    let mut next = tokio::task::spawn_blocking(move || {
        let policy = Policy::default().resolve(&roots);
        Restricted::new(&policy, proxy(), host_env()).map(drop)
    });
    let built = tokio::time::timeout(Duration::from_secs(10), &mut next).await;
    drop(held); // kills the squatter, so a stalled build ends too
    if built.is_err() {
        let _ = next.await;
    }
    assert!(
        built.is_ok(),
        "a sandbox stalled the next build (said {said})"
    );
    assert!(
        said.contains("REFUSED"),
        "the sandbox locked the journal: {said}"
    );
}
