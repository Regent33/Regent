//! Live probes of the macOS tier (Task 2), run as a normal user. macOS
//! ships `sandbox-exec`, curl and git, so they always run there (CI's
//! `sandbox-macos` job). Every fixture is a temp folder, removed when its
//! test ends.
#![cfg(target_os = "macos")]

mod critic;
mod critic_reach;
mod critic_work;
mod killed;
mod processes;
mod protected;
mod repositories;
mod servers;
mod support;

use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[test]
fn every_mac_has_the_tier() {
    assert_eq!(
        regent_sandbox::Seatbelt::status(),
        regent_sandbox::NativeStatus::Ready
    );
}

#[tokio::test]
async fn a_write_outside_the_workspace_is_refused() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let escape = f.outside.join("escape.txt");
    let out = run(&sb, &f, &format!("echo x > '{}'", escape.display())).await;
    assert!(!escape.exists(), "wrote outside: {out:?}");
    assert!(
        text(&out.stderr).contains("Operation not permitted"),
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
async fn reads_of_the_env_file_keys_and_browser_profiles_are_refused() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    for secret in &f.secrets {
        let p = secret.display().to_string();
        // APFS ignores case by default: `.SSH` is the same folder.
        let upper = p.replace("/.ssh/", "/.SSH/").replace("/.env", "/.ENV");
        let out = run(&sb, &f, &format!("cat '{p}'; cat '{upper}'")).await;
        assert!(!text(&out.stdout).contains(SECRET), "{p} leaked: {out:?}");
    }
    // Everything else stays readable: only the secrets are denied.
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
async fn only_the_proxy_reaches_the_network_and_only_for_listed_hosts() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let (port, hits) = server().await;
    // `NO_PROXY` names this computer, so the proxy has to be asked for.
    let cmd = format!("curl -sS --noproxy '' -p --max-time 5 http://127.0.0.1:{port}/");
    let out = run(&sb, &f, &cmd).await;
    assert_eq!(text(&out.stdout), "hello", "{}", text(&out.stderr));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    // Straight there, ignoring the proxy: Seatbelt allows only its port.
    let cmd = format!("curl -sS --noproxy '*' --max-time 5 http://127.0.0.1:{port}/");
    assert_ne!(run(&sb, &f, &cmd).await.code, Some(0));
    let cmd = format!("curl -sS --noproxy '' -p --max-time 5 http://localhost:{port}/");
    assert_ne!(run(&sb, &f, &cmd).await.code, Some(0));
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "a direct connection got through"
    );
    let blocked: Vec<String> = proxy.blocked().into_iter().map(|b| b.host).collect();
    assert_eq!(blocked, ["localhost"]);
}

#[tokio::test]
async fn no_unix_socket_can_be_reached() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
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
    let reached = until(Duration::from_secs(5), || listener.accept().is_ok()).await;
    drop(host);
    assert!(reached, "the control never connected");
}
