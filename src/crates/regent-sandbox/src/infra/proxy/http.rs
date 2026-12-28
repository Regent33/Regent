//! HTTP `CONNECT`: the only request the proxy tunnels.

use super::{Refuse, Shared};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_HEAD: usize = 8192;

/// Reads one request, judges it, and on success answers `200` and returns the
/// open connection to the target plus any bytes the client sent past the head.
pub(super) async fn accept(
    client: &mut TcpStream,
    shared: &Shared,
) -> Option<(TcpStream, Vec<u8>)> {
    let (head, early) = read_head(client).await?;
    let line = head.lines().next().unwrap_or("");
    let &[method, target, version] = line.split(' ').collect::<Vec<_>>().as_slice() else {
        return refuse(client, 400, "Bad Request", "Not an HTTP request line.", "").await;
    };
    if !version.starts_with("HTTP/1.") {
        return refuse(
            client,
            400,
            "Bad Request",
            "Only HTTP/1.x is understood.",
            "",
        )
        .await;
    }
    if method != "CONNECT" {
        let body = "Regent's sandbox proxy only tunnels HTTPS (CONNECT).";
        return refuse(
            client,
            405,
            "Method Not Allowed",
            body,
            "Allow: CONNECT\r\n",
        )
        .await;
    }
    let Some((host, port)) = split_authority(target) else {
        return refuse(client, 400, "Bad Request", "CONNECT needs host:port.", "").await;
    };
    match shared.open(host, port).await {
        Ok(upstream) => {
            client
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await
                .ok()?;
            Some((upstream, early))
        }
        Err(Refuse::Malformed) => {
            refuse(
                client,
                400,
                "Bad Request",
                "That is not a valid host and port.",
                "",
            )
            .await
        }
        Err(Refuse::Blocked) => {
            let body = format!(
                "Regent's sandbox blocked {host}:{port}: it is not on the network allowlist."
            );
            refuse(client, 403, "Forbidden", &body, "").await
        }
        Err(Refuse::Unreachable) => {
            let body = format!("The sandbox proxy could not reach {host}:{port}.");
            refuse(client, 502, "Bad Gateway", &body, "").await
        }
    }
}

/// `host:port` or `[v6]:port`; the port is required.
fn split_authority(target: &str) -> Option<(&str, u16)> {
    let (host, port) = target.rsplit_once(':')?;
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    // A bare IPv6 address without brackets is ambiguous: refuse it.
    if host.contains(':') && !target.starts_with('[') {
        return None;
    }
    Some((host, port.parse().ok()?))
}

/// The request head (up to the blank line) as text, and what follows it.
async fn read_head(client: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut buf = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    loop {
        let n = client.read(&mut chunk).await.ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&chunk[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let early = buf.split_off(end + 4);
            return Some((String::from_utf8_lossy(&buf).into_owned(), early));
        }
        if buf.len() > MAX_HEAD {
            return None;
        }
    }
}

/// Answers and closes. Always `None`, so callers can `return refuse(...)`.
async fn refuse(
    client: &mut TcpStream,
    code: u16,
    reason: &str,
    body: &str,
    extra: &str,
) -> Option<(TcpStream, Vec<u8>)> {
    let msg = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\
         Connection: close\r\n{extra}\r\n{body}",
        body.len()
    );
    let _ = client.write_all(msg.as_bytes()).await;
    let _ = client.shutdown().await;
    None
}
