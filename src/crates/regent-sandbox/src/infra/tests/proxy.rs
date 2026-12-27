//! The proxy against a local echo server on 127.0.0.1: no internet.

use super::*;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// A server that echoes whatever it is sent; returns its port.
async fn echo_server() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut buf = [0u8; 256];
                while let Ok(n) = s.read(&mut buf).await {
                    if n == 0 || s.write_all(&buf[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

/// The echo server's name, and its loopback address (refused unless listed).
const LOCAL: &[&str] = &["localhost", "127.0.0.1"];

async fn proxy(entries: &[&str]) -> Proxy {
    Proxy::start(Allowlist::new(entries)).await.unwrap()
}

/// `CONNECT target`, returning the status line and the open stream.
pub(super) async fn http_connect(p: &Proxy, target: &str) -> (String, TcpStream) {
    let mut s = TcpStream::connect(p.addr()).await.unwrap();
    let req = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut b = [0u8; 1];
        if s.read(&mut b).await.unwrap() == 0 {
            break;
        }
        head.push(b[0]);
    }
    let text = String::from_utf8_lossy(&head).into_owned();
    (text.lines().next().unwrap_or("").to_string(), s)
}

/// A SOCKS5 CONNECT with a domain name (ATYP 3) or an address (ATYP 1).
async fn socks_connect(p: &Proxy, atyp: u8, addr: &[u8], port: u16) -> (u8, TcpStream) {
    let mut s = TcpStream::connect(p.addr()).await.unwrap();
    s.write_all(&[5, 1, 0]).await.unwrap();
    let mut greet = [0u8; 2];
    s.read_exact(&mut greet).await.unwrap();
    assert_eq!(greet, [5, 0]);
    let mut req = vec![5, 1, 0, atyp];
    if atyp == 3 {
        req.push(addr.len() as u8);
    }
    req.extend_from_slice(addr);
    req.extend_from_slice(&port.to_be_bytes());
    s.write_all(&req).await.unwrap();
    let mut reply = [0u8; 10];
    s.read_exact(&mut reply).await.unwrap();
    (reply[1], s)
}

async fn echoes(s: &mut TcpStream) -> bool {
    s.write_all(b"ping").await.unwrap();
    let mut buf = [0u8; 4];
    tokio::time::timeout(Duration::from_secs(5), s.read_exact(&mut buf))
        .await
        .is_ok_and(|r| r.is_ok())
        && &buf == b"ping"
}

#[tokio::test]
async fn proxy_allows_listed_domains_only() {
    let port = echo_server().await;
    let p = proxy(LOCAL).await;

    let (status, mut s) = http_connect(&p, &format!("localhost:{port}")).await;
    assert!(status.contains("200"), "{status}");
    assert!(echoes(&mut s).await, "the tunnel carries bytes both ways");

    let (status, _) = http_connect(&p, &format!("blocked.test:{port}")).await;
    assert!(status.contains("403"), "{status}");
    let (status, _) = http_connect(&p, &format!("sub.localhost:{port}")).await;
    assert!(
        status.contains("403"),
        "a plain entry does not allow subdomains: {status}"
    );

    let (rep, mut s) = socks_connect(&p, 3, b"localhost", port).await;
    assert_eq!(rep, 0);
    assert!(echoes(&mut s).await);
    let (rep, _) = socks_connect(&p, 3, b"blocked.test", port).await;
    assert_eq!(rep, 2, "SOCKS5 'connection not allowed by ruleset'");
}

/// Sandbox critic I8: a listed name resolving to loopback (or link-local,
/// private, unique-local) is refused unless that address is listed too.
#[tokio::test]
async fn an_allowed_name_resolving_to_loopback_is_refused_unless_its_address_is_listed() {
    let port = echo_server().await;
    let p = proxy(&["localhost"]).await;
    let (status, _) = http_connect(&p, &format!("localhost:{port}")).await;
    assert!(status.contains("403"), "{status}");
    let (rep, _) = socks_connect(&p, 3, b"localhost", port).await;
    assert_eq!(rep, 2, "SOCKS5 'connection not allowed by ruleset'");
    assert_eq!(p.blocked().len(), 2, "{:?}", p.blocked());
    let listed = proxy(LOCAL).await;
    let (status, mut s) = http_connect(&listed, &format!("localhost:{port}")).await;
    assert!(status.contains("200"), "{status}");
    assert!(echoes(&mut s).await);
}

#[tokio::test]
async fn a_dotted_entry_does_not_allow_the_apex() {
    // Subdomain matching itself is covered by the allowlist tests; a
    // subdomain here would need DNS.
    let port = echo_server().await;
    let p = proxy(&[".localhost"]).await;
    let (status, _) = http_connect(&p, &format!("localhost:{port}")).await;
    assert!(status.contains("403"), "{status}");
    assert_eq!(p.blocked().len(), 1);
}

#[tokio::test]
async fn proxy_blocks_ip_literals_unless_listed() {
    let port = echo_server().await;
    let p = proxy(&["localhost"]).await;
    for target in [
        format!("127.0.0.1:{port}"),
        format!("[::1]:{port}"),
        format!("2130706433:{port}"),
    ] {
        let (status, _) = http_connect(&p, &target).await;
        assert!(status.contains("403"), "{target}: {status}");
    }
    let (rep, _) = socks_connect(&p, 1, &[127, 0, 0, 1], port).await;
    assert_eq!(rep, 2, "SOCKS5 with an address");
    let (rep, _) = socks_connect(&p, 3, b"127.0.0.1", port).await;
    assert_eq!(rep, 2, "an address sent as a name is still an address");

    let listed = proxy(&["127.0.0.1"]).await;
    let (status, mut s) = http_connect(&listed, &format!("127.0.0.1:{port}")).await;
    assert!(status.contains("200"), "{status}");
    assert!(echoes(&mut s).await);
    let (rep, mut s) = socks_connect(&listed, 1, &[127, 0, 0, 1], port).await;
    assert_eq!(rep, 0);
    assert!(echoes(&mut s).await);
    let (status, _) = http_connect(&listed, &format!("localhost:{port}")).await;
    assert!(
        status.contains("403"),
        "a listed IP does not allow a name: {status}"
    );
}

#[tokio::test]
async fn blocked_requests_are_reported() {
    let port = echo_server().await;
    let p = proxy(LOCAL).await;
    assert!(p.blocked().is_empty());
    let before = SystemTime::now();
    http_connect(&p, &format!("Evil.TEST.:{port}")).await;
    socks_connect(&p, 1, &[10, 0, 0, 7], 8080).await;
    http_connect(&p, &format!("localhost:{port}")).await; // allowed: not reported

    let log = p.blocked();
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!((log[0].host.as_str(), log[0].port), ("evil.test", port));
    assert_eq!((log[1].host.as_str(), log[1].port), ("10.0.0.7", 8080));
    assert!(
        log.iter()
            .all(|b| b.at >= before && b.at <= SystemTime::now())
    );
    assert_eq!(p.blocked(), log, "reading does not clear");
    assert_eq!(p.take_blocked(), log);
    assert!(p.take_blocked().is_empty(), "taking clears");
}

#[tokio::test]
async fn the_blocked_log_keeps_only_the_latest() {
    let p = proxy(&[]).await;
    for i in 0..300u16 {
        http_connect(&p, &format!("h{i}.test:443")).await;
    }
    let log = p.blocked();
    assert_eq!(log.len(), 256);
    assert_eq!(log[0].host, "h44.test");
    assert_eq!(log[255].host, "h299.test");
}

#[tokio::test]
async fn other_requests_are_refused_without_a_tunnel() {
    let p = proxy(LOCAL).await;
    let mut s = TcpStream::connect(p.addr()).await.unwrap();
    s.write_all(b"GET http://localhost/ HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .await
        .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    assert!(out.starts_with("HTTP/1.1 405"), "{out}");

    for bad in [
        "CONNECT localhost HTTP/1.1\r\n\r\n",
        "CONNECT a b c d\r\n\r\n",
        "CONNECT ex\u{0}.com:1 HTTP/1.1\r\n\r\n",
    ] {
        let mut s = TcpStream::connect(p.addr()).await.unwrap();
        s.write_all(bad.as_bytes()).await.unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).await.unwrap();
        assert!(out.starts_with("HTTP/1.1 400"), "{bad:?}: {out}");
    }
    assert!(
        p.blocked().is_empty(),
        "malformed requests are not policy blocks"
    );
}

#[tokio::test]
async fn socks_commands_other_than_connect_are_refused() {
    let p = proxy(LOCAL).await;
    let mut s = TcpStream::connect(p.addr()).await.unwrap();
    s.write_all(&[5, 1, 0]).await.unwrap();
    let mut greet = [0u8; 2];
    s.read_exact(&mut greet).await.unwrap();
    s.write_all(&[5, 2, 0, 1, 127, 0, 0, 1, 0, 80])
        .await
        .unwrap(); // BIND
    let mut reply = [0u8; 10];
    s.read_exact(&mut reply).await.unwrap();
    assert_eq!(reply[1], 7, "command not supported");
}

#[tokio::test]
async fn dropping_the_proxy_cuts_its_tunnels() {
    let port = echo_server().await;
    let p = proxy(LOCAL).await;
    let (_, mut s) = http_connect(&p, &format!("localhost:{port}")).await;
    assert!(echoes(&mut s).await);
    drop(p);
    let mut buf = [0u8; 1];
    let read = tokio::time::timeout(Duration::from_secs(5), s.read(&mut buf)).await;
    assert!(matches!(read, Ok(Ok(0)) | Ok(Err(_))), "{read:?}");
}
