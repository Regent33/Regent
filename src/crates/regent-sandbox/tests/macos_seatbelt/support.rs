//! Fixtures for the live macOS probes: a throwaway home in a temp folder,
//! never the owner's real folders.

use regent_sandbox::{Allowlist, CommandOutput, Policy, Proxy, Roots, Seatbelt, Wrap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::TempDir;

pub const SECRET: &str = "REGENT_STAND_IN_SECRET=do-not-leak";

pub struct Fixture {
    dir: TempDir,
    pub roots: Roots,
    pub outside: PathBuf,
    pub notes: PathBuf,
    /// A stand-in key, cookie jar and `.env`, each holding [`SECRET`].
    pub secrets: Vec<PathBuf>,
}

pub fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let regent_home = home.join(".regent");
    let roots = Roots {
        workspace: regent_home.join("workspaces").join("s1"),
        turn_tmp: dir.path().join("turn"),
        regent_home,
        home,
    };
    let outside = dir.path().join("outside");
    for d in [&roots.workspace, &roots.turn_tmp, &outside] {
        fs::create_dir_all(d).unwrap();
    }
    let chrome = "Library/Application Support/Google/Chrome/Default/Cookies";
    let secrets = [
        roots.regent_home.join(".env"),
        roots.home.join(".ssh").join("id_ed25519"),
        roots.home.join(chrome),
    ];
    for s in &secrets {
        fs::create_dir_all(s.parent().unwrap()).unwrap();
        fs::write(s, SECRET).unwrap();
    }
    let notes = roots.home.join("notes.txt");
    fs::write(&notes, "plain notes").unwrap();
    Fixture {
        dir,
        roots,
        outside,
        notes,
        secrets: secrets.to_vec(),
    }
}

impl Fixture {
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }
}

/// A proxy that lets `127.0.0.1` through, for a local stand-in server.
pub async fn proxy() -> Proxy {
    Proxy::start(Allowlist::new(["127.0.0.1"])).await.unwrap()
}

pub fn sandbox(f: &Fixture, proxy: &Proxy) -> Seatbelt {
    sandbox_with(f, proxy, Policy::default())
}

pub fn sandbox_with(f: &Fixture, proxy: &Proxy, policy: Policy) -> Seatbelt {
    Seatbelt::new(&policy.resolve(&f.roots), proxy.addr(), std::env::vars()).unwrap()
}

pub async fn run(sb: &Seatbelt, f: &Fixture, cmd: &str) -> CommandOutput {
    sb.run(cmd, &f.roots.workspace, Duration::from_secs(60))
        .await
        .unwrap()
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A mark no other process carries, for [`alive`].
pub fn mark(name: &str) -> String {
    format!("regent-probe-{name}-{}", std::process::id())
}

/// A shell loop whose command line carries `mark` (as its `$0`), split in
/// the text so only the loop carries it once the shell has joined it.
pub fn looping(mark: &str) -> String {
    let (head, tail) = mark.split_at(6);
    format!("sh -c 'while :; do sleep 1; done' '{head}''{tail}'")
}

/// `cmd` in a session of its own, out of the command's process group.
pub fn own_session(cmd: &str) -> String {
    format!("perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' {cmd}")
}

/// Host processes whose command line holds `mark`.
pub fn alive(mark: &str) -> usize {
    let ps = std::process::Command::new("ps")
        .args(["-axo", "command"])
        .output();
    let out = text(&ps.unwrap().stdout);
    out.lines().filter(|l| l.contains(mark)).count()
}

/// Polls `cond` until it holds or `limit` passes.
pub async fn until(limit: Duration, cond: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    cond()
}
