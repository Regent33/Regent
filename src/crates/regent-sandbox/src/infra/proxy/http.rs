//! The HTTP half of the proxy: `CONNECT`, which opens a tunnel, and a plain
//! request for an `http://` address, which is passed on (apt and many a package
//! list still have those).

use super::{Refuse, Shared};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// A browser's cookies alone may take some of it.
const MAX_HEAD: usize = 64 << 10;

/// Reads one request, judges it, and on success returns the open connection to
/// the target plus the bytes to send there first. A `CONNECT` is answered
/// `200` before; a plain request is answered by the target.
pub(super) async fn accept(
    client: &mut TcpStream,
    shared: &Shared,
) -> Option<(TcpStream, Vec<u8>)> {
    let (head, mut early) = read_head(client).await?;
    let text = String::from_utf8_lossy(&head);
    let line = text.lines().next().unwrap_or("");
    let &[method, target, version] = line.split(' ').collect::<Vec<_>>().as_slice() else {
        return refuse(client, 400, "Bad Request", "Not an HTTP request line.").await;
    };
    if !version.starts_with("HTTP/1.") {
        return refuse(client, 400, "Bad Request", "Only HTTP/1.x is understood.").await;
    }
    let plain = method != "CONNECT";
    let place = match plain {
        false => split_authority(target).map(|(host, port)| (host, port, String::new())),
        true => split_address(target),
    };
    let Some((host, port, path)) = place else {
        let body = "Regent's sandbox proxy takes CONNECT host:port and plain http:// addresses.";
        return refuse(client, 400, "Bad Request", body).await;
    };
    match shared.open(host, port).await {
        Ok(upstream) if plain => {
            let mut sent = forwarded(&head, &format!("{method} {path} {version}"), target);
            sent.append(&mut early);
            Some((upstream, sent))
        }
        Ok(upstream) => {
            client
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await
                .ok()?;
            Some((upstream, early))
        }
        Err(Refuse::Malformed) => {
            let body = "That is not a valid host and port.";
            refuse(client, 400, "Bad Request", body).await
        }
        Err(Refuse::Blocked) => {
            let body = format!(
                "Regent's sandbox blocked {host}:{port}: it is not on the network allowlist."
            );
            refuse(client, 403, "Forbidden", &body).await
        }
        Err(Refuse::Unreachable) => {
            let body = format!("The sandbox proxy could not reach {host}:{port}.");
            refuse(client, 502, "Bad Gateway", &body).await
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

/// The `host[:port]` of an `http://` address. A name before it is a sign-in,
/// which no program sends to a proxy.
fn authority(target: &str) -> Option<&str> {
    let (scheme, rest) = target.split_at_checked(7)?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let fine = scheme.eq_ignore_ascii_case("http://") && !rest[..end].contains('@');
    fine.then(|| &rest[..end])
}

/// Host, port and path of an `http://` address.
fn split_address(target: &str) -> Option<(&str, u16, String)> {
    let authority = authority(target)?;
    let path = &target[7 + authority.len()..];
    let path = match path.starts_with('/') {
        true => path.to_owned(),
        false => format!("/{path}"),
    };
    let bare = authority
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'));
    let (host, port) = match bare {
        Some(host) => (host, 80),
        None if !authority.contains(':') => (authority, 80),
        None => split_authority(authority)?,
    };
    Some((host, port, path))
}

/// The head as the target gets it: its own path, and the host that was judged,
/// whatever the program wrote there. One request for each connection: the next
/// may be for another host.
fn forwarded(head: &[u8], line: &str, target: &str) -> Vec<u8> {
    let host = authority(target).unwrap_or_default();
    let mut out = format!("{line}\r\nHost: {host}\r\nConnection: close\r\n").into_bytes();
    let mut dropped = false;
    for line in head.split(|b| *b == b'\n').skip(1) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let name = line.split(|b| *b == b':').next().unwrap_or_default();
        // A line that begins with a space goes on with the one before.
        if !line.starts_with(b" ") && !line.starts_with(b"\t") {
            let name = String::from_utf8_lossy(name).trim().to_ascii_lowercase();
            dropped = matches!(&*name, "host" | "connection" | "keep-alive")
                || name.starts_with("proxy-");
        }
        if !dropped && !line.is_empty() {
            out.extend([line, b"\r\n"].concat());
        }
    }
    out.extend(b"\r\n");
    out
}

/// The request head (up to the blank line), and what follows it.
async fn read_head(client: &mut TcpStream) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut buf = Vec::with_capacity(512);
    let mut chunk = [0u8; 4096];
    loop {
        let n = client.read(&mut chunk).await.ok().filter(|n| *n > 0)?;
        // The end may have come in two pieces.
        let seen = buf.len().saturating_sub(3);
        buf.extend_from_slice(&chunk[..n]);
        if let Some(end) = buf[seen..].windows(4).position(|w| w == b"\r\n\r\n") {
            let early = buf.split_off(seen + end + 4);
            return Some((buf, early));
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
) -> Option<(TcpStream, Vec<u8>)> {
    let msg = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = client.write_all(msg.as_bytes()).await;
    let _ = client.shutdown().await;
    None
}
