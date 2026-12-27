//! Fixtures for the live Linux probes: a throwaway home in a folder under
//! the real home, never the owner's real folders. Not under `/tmp`: the
//! sandbox gets a fresh `/tmp`, so a path there would be missing inside
//! rather than read-only, and prove less.

use regent_sandbox::{Allowlist, Bubblewrap, CommandOutput, Policy, Proxy, Roots, Wrap};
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
    let base = std::env::var_os("HOME").expect("HOME");
    let dir = (tempfile::Builder::new().prefix(".regent-bwrap-probe-"))
        .tempdir_in(base)
        .unwrap();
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
    let secrets = [
        roots.regent_home.join(".env"),
        roots.home.join(".ssh").join("id_ed25519"),
        (roots.home.join(".config/google-chrome/Default")).join("Cookies"),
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

pub fn sandbox(f: &Fixture, proxy: &Proxy) -> Bubblewrap {
    let policy = Policy::default().resolve(&f.roots);
    Bubblewrap::new(&policy, proxy.addr(), std::env::vars()).unwrap()
}

pub async fn run(sb: &Bubblewrap, f: &Fixture, cmd: &str) -> CommandOutput {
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

/// A shell loop whose command line carries `mark` (as its `$0`). The mark
/// is split in the text, so bwrap's own arguments don't carry it: only the
/// loop does, once the shell has joined it.
pub fn looping(mark: &str) -> String {
    let (head, tail) = mark.split_at(6);
    format!("sh -c 'while :; do sleep 1; done' '{head}''{tail}'")
}

/// Host processes whose command line holds `mark`. The sandbox's own PIDs
/// are another namespace's: the host sees every one of them here.
pub fn alive(mark: &str) -> usize {
    let procs = fs::read_dir("/proc").unwrap().flatten();
    let lines = procs.filter_map(|e| fs::read(e.path().join("cmdline")).ok());
    lines
        .filter(|l| l.windows(mark.len()).any(|w| w == mark.as_bytes()))
        .count()
}

/// Polls `cond` until it holds or `limit` passes.
pub async fn until(limit: Duration, cond: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    cond()
}
