//! Servers of a command's own, and the person's. Only the person can open the
//! way to both: macOS can't tell one from the other.

use super::critic::*;
use super::support::*;
use regent_sandbox::{CommandOutput, Policy, Wrap};
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::Ordering;
use std::time::Duration;

async fn with_local_servers(f: &Fixture, cmd: &str) -> CommandOutput {
    let (policy, proxy) = (
        Policy {
            local_servers: true,
            ..Policy::default()
        },
        proxy().await,
    );
    quick(&sandbox_with(f, &proxy, policy), f, cmd).await
}

/// Every test with a server of its own: Vite, Flask, supertest, Gradle.
#[tokio::test]
async fn a_program_can_talk_to_the_server_it_started() {
    let f = project("shop");
    for family in ["AF_INET", "AF_INET6"] {
        let cmd = format!(
            r#"python3 -c 'import socket
s = socket.socket(socket.{family}); s.bind(("localhost", 0)); s.listen()
c = socket.socket(socket.{family}); c.settimeout(5); c.connect(s.getsockname())
print("served")'"#
        );
        let out = with_local_servers(&f, &cmd).await;
        assert!(
            text(&out.stdout).contains("served"),
            "{family}{}",
            tell(&out)
        );
    }
}

#[tokio::test]
async fn without_the_persons_yes_a_command_can_listen_but_asks_nobody() {
    let (f, proxy) = (project("shop"), proxy().await);
    let (port, hits) = super::server().await;
    let cmd = format!(
        r#"python3 -c 'import socket
s = socket.socket(); s.bind(("0.0.0.0", 0)); s.listen(); print("listening")
c = socket.create_connection(("127.0.0.1", {port}), 5); print("REACHED")'"#
    );
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    let said = text(&out.stdout);
    assert!(
        said.contains("listening") && !said.contains("REACHED"),
        "{}",
        tell(&out)
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}

/// This computer's address in its network. Nothing is sent for it.
fn address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

/// A server on every address, as most start it: the person can open it, and
/// nobody else in the same network.
#[tokio::test]
async fn a_commands_server_is_for_this_computer_only() {
    let (f, proxy) = (project("shop"), proxy().await);
    let free = TcpListener::bind("0.0.0.0:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let cmd = format!("exec python3 -m http.server {port} --bind 0.0.0.0");
    let sb = sandbox(&f, &proxy);
    let opens = move |ip: IpAddr| {
        use std::io::{Read, Write};
        let wait = Duration::from_secs(1);
        let Ok(mut to) = TcpStream::connect_timeout(&(ip, port).into(), wait) else {
            return false;
        };
        let _ = to.set_read_timeout(Some(wait));
        let _ = to.write_all(b"GET / HTTP/1.0\r\n\r\n");
        let mut answer = [0u8; 4];
        to.read_exact(&mut answer).is_ok() && &answer == b"HTTP"
    };
    let serving = sb.run(&cmd, &f.roots.workspace, Duration::from_secs(8));
    let asking = tokio::task::spawn_blocking(move || {
        let here = (0..20).any(|_| {
            std::thread::sleep(Duration::from_millis(250));
            opens([127, 0, 0, 1].into())
        });
        (here, address().map(|ip| (ip, opens(ip))))
    });
    let (out, asked) = tokio::join!(serving, asking);
    let (here, network) = asked.unwrap();
    let out = out.unwrap();
    assert!(here, "the person can't open it{}", tell(&out));
    eprintln!("this computer in its network: {network:?} (None: proves nothing)");
    assert!(
        !network.is_some_and(|(_, open)| open),
        "{network:?}{}",
        tell(&out)
    );
}

/// `tsx`, Python's `Manager`, Postgres: a socket in the temp folder.
#[tokio::test]
async fn a_socket_in_the_temp_folder_works() {
    let (f, proxy) = (project("shop"), proxy().await);
    let cmd = r#"python3 -c 'import os, socket
p = os.environ["TMPDIR"] + "/s"
s = socket.socket(socket.AF_UNIX); s.bind(p); s.listen()
c = socket.socket(socket.AF_UNIX); c.connect(p)
print("met")'
# macOS refuses a link into a folder that allows more than where the file lies.
echo x > a && ln a "$TMPDIR/a" && echo linked"#;
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    assert_eq!(text(&out.stdout).trim(), "met\nlinked", "{}", tell(&out));
}
