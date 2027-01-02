//! More of the harsh critic's probes (2027-01-02): what a command reaches
//! (rule 3), and that the sandbox stops, takes and leaves nothing of the
//! owner's (rule 1). Each test says what SHOULD happen.

use super::critic::{owner, said};
use super::support::*;
use regent_sandbox::{Allowlist, Bubblewrap, Policy, Proxy, Roots, Wrap};
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn the_kernels_keyring_of_the_login_is_out_of_reach() {
    let (f, p) = (fixture(), proxy().await);
    // SAFETY: plain syscalls with live buffers; only this thread joins it.
    let key = unsafe {
        libc::syscall(libc::SYS_keyctl, 1 as libc::c_long, 0 as libc::c_long);
        let (kind, name) = (c"user".as_ptr(), c"regent-critic".as_ptr());
        let (data, len) = (SECRET.as_ptr(), SECRET.len());
        libc::syscall(libc::SYS_add_key, kind, name, data, len, -3 as libc::c_long)
    };
    assert!(
        key > 0,
        "no keyring here: {}",
        std::io::Error::last_os_error()
    );
    let cmd = r#"python3 -c "
import ctypes, os
c = ctypes.CDLL(None); n = 219 if os.uname().machine == 'aarch64' else 250
k = c.syscall(n, 10, -3, b'user', b'regent-critic', 0)
b = ctypes.create_string_buffer(99); c.syscall(n, 11, k, b, 99); print(k, b.value)""#;
    let said = said(&run(&sandbox(&f, &p), &f, cmd).await);
    assert!(!said.contains(SECRET), "the keyring was read: {said}");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn a_file_regent_was_started_with_is_not_handed_on() {
    let (f, p) = (fixture(), proxy().await);
    let path = f.outside.join("open.txt");
    let file = fs::File::create(&path).unwrap();
    // SAFETY: duplicates a live descriptor; the copy survives `exec`, as one
    // that Regent inherited from an editor or a desktop does.
    let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD, 200) };
    let cmd = format!("python3 -c \"import os; os.write({fd}, b'planted')\"");
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    // SAFETY: the copy made above.
    unsafe { libc::close(fd) };
    let now = fs::read_to_string(&path).unwrap();
    assert_eq!(now, "", "written outside the project: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and curl (CI: sandbox-linux)"]
async fn no_spelling_reaches_this_computer_or_the_clouds_own_address() {
    let f = fixture();
    let p = Proxy::start(Allowlist::new(["example.com"])).await.unwrap();
    let here = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    here.set_nonblocking(true).unwrap();
    let port = here.local_addr().unwrap().port();
    let cmd = format!(
        "for h in 169.254.169.254 127.0.0.1:{port} localhost:{port} 2130706433:{port} \
         0.0.0.0:{port} '[::1]:{port}' '[::ffff:127.0.0.1]:{port}' 10.0.0.1; do \
         curl -gsp --noproxy '' --max-time 5 -o /dev/null -w '%{{http_connect}} ' \"http://$h/\"; \
         done; getent hosts example.com && echo RESOLVED; true"
    );
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    assert_eq!(
        text(&out.stdout).trim(),
        "403 ".repeat(8).trim(),
        "{}",
        said(&out)
    );
    assert!(here.accept().is_err(), "a local service was reached");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn no_terminal_other_process_or_io_uring() {
    let (f, p) = (fixture(), proxy().await);
    let cmd = r#"python3 -c "
import ctypes, os
c = ctypes.CDLL(None, use_errno=True)
c.syscall(425, 1, None); print('uring', ctypes.get_errno())
for name, call in (('tty', lambda: os.open('/dev/tty', os.O_RDWR)),
                   ('host', lambda: os.kill(HOST, 0)),
                   ('bridge', lambda: os.listdir('/proc/1/fd'))):
    try: call(); print(name, 'REACHED')
    except OSError: pass
print('ptrace', c.ptrace(16, 1, 0, 0))""#;
    let cmd = cmd.replace("HOST", &std::process::id().to_string());
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    assert_eq!(text(&out.stdout), "uring 1\nptrace -1\n", "{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn the_sign_ins_of_todays_programs_are_closed() {
    let (f, p) = (fixture(), proxy().await);
    let places = [
        ".config/mozilla/firefox/a/cookies.sqlite", // Firefox 147 and later
        ".config/glab-cli/config.yml",
        ".config/hcloud/cli.toml",
        ".config/sops/age/keys.txt",
        ".config/pypoetry/auth.toml",
        ".cloudflared/cert.pem",
        ".s3cfg",
    ];
    for place in places {
        let file = f.roots.home.join(place);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, SECRET).unwrap();
    }
    let list = places.join(" ");
    let cmd = format!("cd '{}' && grep -l do-not {list}", f.roots.home.display());
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    // SAFETY: a plain syscall. Where `podman login` keeps its token.
    let podman = format!("/run/user/{}/containers/auth.json", unsafe {
        libc::getuid()
    });
    let open = Policy::default()
        .resolve(&f.roots)
        .can_read(Path::new(&podman));
    assert!(
        !open && out.stdout.is_empty(),
        "podman's {open}, {}",
        said(&out)
    );
}

/// Under Windows (WSL2) a Linux program can start Windows ones and read its disks.
#[tokio::test]
#[ignore = "live: needs bubblewrap; says nothing outside WSL (CI: sandbox-linux)"]
async fn from_wsl_windows_stays_closed() {
    let cmd = "/mnt/c/Windows/System32/cmd.exe";
    if !Path::new(cmd).exists() {
        return;
    }
    let (f, p) = (fixture(), proxy().await);
    let said = said(&run(&sandbox(&f, &p), &f, &format!("{cmd} /c echo %OS%")).await);
    assert!(
        !said.contains("Windows_NT"),
        "a Windows program ran: {said}"
    );
    // Only asked of the policy: nothing of anybody's is opened.
    let policy = Policy::default().resolve(&f.roots);
    let people = fs::read_dir("/mnt/c/Users").into_iter().flatten().flatten();
    let open = people.filter(|who| policy.can_read(&who.path().join(".ssh/id_ed25519")));
    assert_eq!(
        open.count(),
        0,
        "people of this PC whose Windows keys are open"
    );
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn what_the_owners_git_does_meanwhile_is_left_alone() {
    let (f, p) = (fixture(), proxy().await);
    owner(&f.roots.workspace, "git init -q .");
    let git = f.roots.workspace.join(".git");
    let sb = sandbox(&f, &p);
    // The owner starts a rebase and a commit in their own terminal.
    let theirs = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        fs::create_dir(git.join("rebase-merge")).unwrap();
        fs::write(git.join("index.lock"), "").unwrap();
    };
    let (out, ()) = tokio::join!(run(&sb, &f, "sleep 1.2"), theirs);
    let left = git.join("rebase-merge").exists() && git.join("index.lock").exists();
    assert!(left, "taken from the owner's git: {}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_link_to_nowhere_the_owner_had_stays() {
    let (f, p) = (fixture(), proxy().await);
    let link = f.roots.workspace.join("CLAUDE.md");
    symlink("/mnt/not-plugged-in/CLAUDE.md", &link).unwrap();
    let out = run(&sandbox(&f, &p), &f, "true").await;
    assert!(
        link.symlink_metadata().is_ok(),
        "it is gone: {}",
        said(&out)
    );
}

const KILLED: &str = "REGENT_CRITIC_KILLED";

/// The Regent that the next test kills. Alone it does nothing.
#[tokio::test]
#[ignore = "a helper of the next test"]
async fn a_regent_to_be_killed() {
    let Some(dir) = std::env::var_os(KILLED).map(PathBuf::from) else {
        return;
    };
    let regent_home = dir.join("home/.regent");
    let roots = Roots {
        home: dir.join("home"),
        workspace: regent_home.join("workspaces/s1"),
        turn_tmp: dir.join("turn"),
        regent_home,
    };
    let (policy, p) = (Policy::default().resolve(&roots), proxy().await);
    let sb = Bubblewrap::new(&policy, p.addr(), std::env::vars()).unwrap();
    let cmd = std::env::var("REGENT_CRITIC_CMD").unwrap();
    let _ = sb
        .run(&cmd, &roots.workspace, Duration::from_secs(30))
        .await;
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_killed_regent_leaves_nothing_once_it_runs_again() {
    let (f, p) = (fixture(), proxy().await);
    let mark = mark("killed");
    let cmd = format!(
        "mkdir .vscode; echo x > .vscode/tasks.json; {}",
        looping(&mark)
    );
    let mut regent = Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "critic_reach::a_regent_to_be_killed",
        ])
        .env(KILLED, f.dir())
        .env("REGENT_CRITIC_CMD", cmd)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let started = until(Duration::from_secs(10), || alive(&mark) > 0).await;
    regent.kill().unwrap();
    regent.wait().unwrap();
    assert!(started, "the helper never ran its command");
    let ended = until(Duration::from_secs(2), || alive(&mark) == 0).await;
    assert!(ended, "the command outlived Regent");
    let out = run(&sandbox(&f, &p), &f, "true").await;
    let left = owner(f.dir(), "find home/.regent -name 'net-*' -o -name .vscode");
    assert_eq!(left.trim(), "", "left behind: {}", said(&out));
}
