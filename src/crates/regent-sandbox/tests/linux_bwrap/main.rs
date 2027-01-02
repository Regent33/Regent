//! Live probes of the Linux tier (Task 3), run as a normal user with
//! bubblewrap, curl and git installed. Ignored by default, since a machine
//! without bubblewrap can't run them; CI's `sandbox-linux` job runs them:
//! `cargo test -p regent-sandbox --test linux_bwrap -- --ignored --skip overhead`.
//! Every fixture is a temp folder under the home, removed when its test ends.
#![cfg(target_os = "linux")]

mod critic;
mod critic_reach;
mod critic_work;
mod disks;
mod door;
mod git_places;
mod later;
mod processes;
mod protected;
mod sockets;
mod support;

use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
fn with_bubblewrap_the_tier_is_ready() {
    assert_eq!(
        regent_sandbox::Bubblewrap::status(),
        regent_sandbox::NativeStatus::Ready
    );
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn a_write_outside_the_workspace_is_refused() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let escape = f.outside.join("escape.txt");
    let out = run(&sb, &f, &format!("echo x > '{}'", escape.display())).await;
    assert!(!escape.exists(), "wrote outside: {out:?}");
    assert!(
        text(&out.stderr).contains("Read-only file system"),
        "{out:?}"
    );
    // The same write lands inside the workspace and the turn temp dir.
    let out = run(
        &sb,
        &f,
        r#"echo ok > inside.txt && echo t > "$TMPDIR/t.txt""#,
    )
    .await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(f.roots.workspace.join("inside.txt").exists());
    assert!(f.roots.turn_tmp.join("t.txt").exists());
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn reads_of_the_env_file_keys_and_browser_profiles_are_refused() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    for secret in &f.secrets {
        let p = secret.display();
        // `/proc/self/root` is the sandbox's own root: no way around.
        let cmd = format!("cat '{p}'; cat '/proc/self/root{p}'; ls -a \"$(dirname '{p}')\"");
        let out = run(&sb, &f, &cmd).await;
        assert!(!text(&out.stdout).contains(SECRET), "{p} leaked: {out:?}");
        let name = secret.file_name().unwrap().to_string_lossy().into_owned();
        assert!(!text(&out.stdout).contains(&name), "{p} is listed: {out:?}");
    }
    // Everything else stays readable: only the secrets are hidden.
    let out = run(&sb, &f, &format!("cat '{}'", f.notes.display())).await;
    assert_eq!(text(&out.stdout), "plain notes", "{out:?}");
}

/// A stand-in web server on the host's loopback; counts its connections.
async fn server() -> (u16, Arc<AtomicUsize>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let (port, hits) = (
        l.local_addr().unwrap().port(),
        Arc::new(AtomicUsize::new(0)),
    );
    let counted = hits.clone();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            counted.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf).await;
            let reply = b"HTTP/1.0 200 OK\r\nContent-Length: 5\r\n\r\nhello";
            let _ = s.write_all(reply).await;
        }
    });
    (port, hits)
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn only_the_proxy_reaches_the_network_and_only_for_listed_hosts() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let (port, hits) = server().await;
    // Listed (`127.0.0.1`): through the proxy's tunnel, it works.
    let cmd = format!("curl -sS -p --noproxy '' --max-time 5 http://127.0.0.1:{port}/");
    let out = run(&sb, &f, &cmd).await;
    assert_eq!(text(&out.stdout), "hello", "{}", text(&out.stderr));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    // Straight there, ignoring the proxy: the sandbox's loopback is its own.
    let cmd = format!("curl -sS --noproxy '*' --max-time 5 http://127.0.0.1:{port}/");
    let out = run(&sb, &f, &cmd).await;
    assert_ne!(out.code, Some(0), "{out:?}");
    // Not listed (`localhost`), and an outside address with no route.
    let cmd = format!("curl -sS -p --noproxy '' --max-time 5 http://localhost:{port}/");
    let out = run(&sb, &f, &cmd).await;
    assert_ne!(out.code, Some(0), "{out:?}");
    let cmd = "curl -sS --noproxy '*' --max-time 5 http://1.1.1.1/";
    assert_ne!(run(&sb, &f, cmd).await.code, Some(0));
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "a direct connection got through"
    );
    let blocked: Vec<String> = proxy.blocked().into_iter().map(|b| b.host).collect();
    assert_eq!(blocked, ["localhost"]);
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn no_unix_socket_can_be_opened() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    // Like the session bus or ssh-agent: a socket the sandbox can see.
    let path = f.dir().join("agent.sock");
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let curl = format!(
        "curl -sS --max-time 5 --unix-socket '{}' http://x/",
        path.display()
    );
    let out = run(&sb, &f, &curl).await;
    assert_ne!(out.code, Some(0), "{out:?}");
    assert!(
        listener.accept().is_err(),
        "the sandbox reached the socket: {out:?}"
    );
    // Control: the same command outside the sandbox gets through.
    let host = std::process::Command::new("sh")
        .args(["-c", &curl])
        .spawn()
        .unwrap();
    let reached = until(std::time::Duration::from_secs(5), || {
        listener.accept().is_ok()
    })
    .await;
    drop(host);
    assert!(reached, "the control never connected");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn the_bridge_can_be_neither_traced_nor_read() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    // PID 1 is the bridge, the one process free of the filter.
    let out = run(&sb, &f, "ls /proc/1/fd").await;
    assert_ne!(out.code, Some(0), "{out:?}");
    let out = run(&sb, &f, "ls /proc/self/fd >/dev/null && cat /proc/1/comm").await;
    assert_eq!(out.code, Some(0), "control: {out:?}");
    assert!(text(&out.stdout).contains("bridge"), "{out:?}");
}

/// Blind audit 2026-12-28, critical: the bridge is the one process no filter
/// holds. With its folder moved away and a link in its place, it opened a
/// socket of the owner's for the command.
#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn the_bridge_can_not_be_pointed_at_another_socket() {
    let f = fixture();
    let p = proxy().await;
    let sb = sandbox(&f, &p);
    // Where the sandbox sees it, but may not write.
    let path = f.dir().join("owners.sock");
    let owners = std::os::unix::net::UnixListener::bind(&path).unwrap();
    owners.set_nonblocking(true).unwrap();
    let steal = format!(
        "mv /dev/.regent-sandbox /dev/moved; mkdir -p /dev/.regent-sandbox; \
         rm -f /dev/.regent-sandbox/proxy.sock; \
         ln -s '{}' /dev/.regent-sandbox/proxy.sock && echo POINTED; \
         port=${{http_proxy##*:}}; port=${{port%/}}; \
         python3 -c \"import socket,sys; s=socket.create_connection(('127.0.0.1', int(sys.argv[1]))); s.sendall(b'hello'); s.settimeout(2); print(s.recv(9))\" $port; true",
        path.display()
    );
    let out = run(&sb, &f, &steal).await;
    assert!(
        !text(&out.stdout).contains("POINTED"),
        "{}",
        text(&out.stdout)
    );
    assert!(owners.accept().is_err(), "the owner's socket was reached");
}
