//! SOCKS5 (RFC 1928): no authentication, the CONNECT command only.

use super::{Refuse, Shared};
use std::net::{Ipv4Addr, Ipv6Addr};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const SUCCEEDED: u8 = 0;
const FAILURE: u8 = 1;
const NOT_ALLOWED: u8 = 2;
const UNREACHABLE: u8 = 4;
const COMMAND_UNSUPPORTED: u8 = 7;
const ADDRESS_UNSUPPORTED: u8 = 8;

/// Negotiates, judges the target, and on success answers and returns the open
/// connection to it. Bytes the client sent early stay in the socket.
pub(super) async fn accept(
    client: &mut TcpStream,
    shared: &Shared,
) -> Option<(TcpStream, Vec<u8>)> {
    let mut greeting = [0u8; 2];
    client.read_exact(&mut greeting).await.ok()?;
    let mut methods = vec![0u8; greeting[1] as usize];
    client.read_exact(&mut methods).await.ok()?;
    if greeting[0] != 5 || !methods.contains(&0) {
        client.write_all(&[5, 0xFF]).await.ok()?;
        return None;
    }
    client.write_all(&[5, 0]).await.ok()?;

    let mut head = [0u8; 4];
    client.read_exact(&mut head).await.ok()?;
    if head[0] != 5 {
        return None;
    }
    // The whole request is read before any refusal: closing with bytes unread
    // makes the OS reset the connection and the client never sees the reply.
    let host = match head[3] {
        1 => Ipv4Addr::from(read::<4>(client).await?).to_string(),
        4 => Ipv6Addr::from(read::<16>(client).await?).to_string(),
        3 => {
            let [len] = read::<1>(client).await?;
            let mut name = vec![0u8; len as usize];
            client.read_exact(&mut name).await.ok()?;
            match String::from_utf8(name) {
                Ok(name) => name,
                Err(_) => return answer(client, FAILURE).await,
            }
        }
        _ => return answer(client, ADDRESS_UNSUPPORTED).await,
    };
    let port = u16::from_be_bytes(read::<2>(client).await?);
    if head[1] != 1 {
        return answer(client, COMMAND_UNSUPPORTED).await;
    }

    match shared.open(&host, port).await {
        Ok(upstream) => {
            answer(client, SUCCEEDED).await;
            Some((upstream, Vec::new()))
        }
        Err(Refuse::Malformed) => answer(client, FAILURE).await,
        Err(Refuse::Blocked) => answer(client, NOT_ALLOWED).await,
        Err(Refuse::Unreachable) => answer(client, UNREACHABLE).await,
    }
}

async fn read<const N: usize>(client: &mut TcpStream) -> Option<[u8; N]> {
    let mut buf = [0u8; N];
    client.read_exact(&mut buf).await.ok()?;
    Some(buf)
}

/// Sends a reply with the given code. Always `None` (callers `return` it for
/// every code but success, whose caller ignores it).
async fn answer(client: &mut TcpStream, code: u8) -> Option<(TcpStream, Vec<u8>)> {
    let _ = client.write_all(&[5, code, 0, 1, 0, 0, 0, 0, 0, 0]).await;
    None
}
