//! The host-side allow-only proxy every sandbox tier routes its network
//! through. One listener on 127.0.0.1 speaks HTTP `CONNECT` and SOCKS5 (the
//! first byte says which). A target is tunnelled only if the allowlist names
//! it; every other request is refused and written to the blocked log.
//!
//! ponytail: plain `GET http://...` forwarding is not implemented (a
//! non-CONNECT request gets a 405); add it when a tool needs http:// through
//! HTTP_PROXY. An allowed name is resolved on every connect, and only its
//! public addresses that aren't this machine's own (or one listed itself)
//! are dialled: see `is_public` and `own`.

mod http;
mod socks;

use crate::domain::allowlist::{Allowlist, is_public, is_valid_host, normalize_host};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream, lookup_host};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;

/// The blocked log keeps this many of the latest refusals.
const MAX_BLOCKED: usize = 256;
/// Connections served at once; more are dropped at the door.
const MAX_CONNECTIONS: usize = 128;
/// The whole handshake, including the connect to the target.
const HANDSHAKE: Duration = Duration::from_secs(30);
const CONNECT: Duration = Duration::from_secs(10);

/// A request the proxy refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockedRequest {
    /// Lowercased, no brackets, no trailing dot.
    pub host: String,
    pub port: u16,
    pub at: SystemTime,
}

/// A running proxy. Dropping it closes the port and every open tunnel.
pub struct Proxy {
    addr: SocketAddr,
    shared: Arc<Shared>,
    task: JoinHandle<()>,
}

struct Shared {
    allow: Allowlist,
    blocked: Mutex<VecDeque<BlockedRequest>>,
}

/// Why a target was not opened; each protocol answers it in its own way.
enum Refuse {
    /// Not a host and port we can read: not a policy decision, not logged.
    Malformed,
    Blocked,
    Unreachable,
}

impl Proxy {
    /// Binds 127.0.0.1 on an ephemeral port and starts serving.
    pub async fn start(allow: Allowlist) -> std::io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let addr = listener.local_addr()?;
        let shared = Arc::new(Shared {
            allow,
            blocked: Mutex::default(),
        });
        let task = tokio::spawn(accept_loop(listener, shared.clone()));
        Ok(Self { addr, shared, task })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// The most recent refused requests, oldest first.
    pub fn blocked(&self) -> Vec<BlockedRequest> {
        self.log().iter().cloned().collect()
    }

    /// Like [`Proxy::blocked`], and forgets what it returns: the next call
    /// reports only what was refused since.
    pub fn take_blocked(&self) -> Vec<BlockedRequest> {
        self.log().drain(..).collect()
    }

    fn log(&self) -> std::sync::MutexGuard<'_, VecDeque<BlockedRequest>> {
        self.shared
            .blocked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        // Aborting the accept loop drops its JoinSet, which aborts every tunnel.
        self.task.abort();
    }
}

impl Shared {
    /// The one place a target is judged: syntax, then the allowlist, then the
    /// connect.
    async fn open(&self, host: &str, port: u16) -> Result<TcpStream, Refuse> {
        let host = normalize_host(host);
        if port == 0 || !is_valid_host(&host) {
            return Err(Refuse::Malformed);
        }
        if !self.allow.allows(&host) {
            self.log_blocked(host, port);
            return Err(Refuse::Blocked);
        }
        // Resolved here, on every connect, and only a vetted address is
        // dialled, so a name re-pointed between the check and the connect
        // (DNS rebinding) gets nowhere (sandbox critic I8).
        let resolved: Vec<SocketAddr> = match lookup_host((host.as_str(), port)).await {
            Ok(addrs) => addrs.collect(),
            Err(_) => return Err(Refuse::Unreachable),
        };
        let dialable = |ip| self.allow.lists_ip(ip) || (is_public(ip) && !own(ip));
        let vetted: Vec<SocketAddr> = (resolved.iter().copied())
            .filter(|a| dialable(a.ip()))
            .collect();
        if vetted.is_empty() && !resolved.is_empty() {
            self.log_blocked(host, port);
            return Err(Refuse::Blocked);
        }
        for addr in vetted {
            if let Ok(Ok(stream)) = timeout(CONNECT, TcpStream::connect(addr)).await {
                return Ok(stream);
            }
        }
        Err(Refuse::Unreachable)
    }

    fn log_blocked(&self, host: String, port: u16) {
        let mut log = self.blocked.lock().unwrap_or_else(PoisonError::into_inner);
        if log.len() == MAX_BLOCKED {
            log.pop_front();
        }
        log.push_back(BlockedRequest {
            host,
            port,
            at: SystemTime::now(),
        });
    }
}

async fn accept_loop(listener: TcpListener, shared: Arc<Shared>) {
    let mut conns = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) if conns.len() < MAX_CONNECTIONS => {
                    conns.spawn(serve(stream, shared.clone()));
                }
                Ok(_) => {}
                Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
            },
            Some(_) = conns.join_next() => {}
        }
    }
}

async fn serve(mut client: TcpStream, shared: Arc<Shared>) {
    let opened = timeout(HANDSHAKE, async {
        let mut first = [0u8; 1];
        client.peek(&mut first).await.ok().filter(|n| *n == 1)?;
        if first[0] == 5 {
            socks::accept(&mut client, &shared).await
        } else {
            http::accept(&mut client, &shared).await
        }
    })
    .await;
    let Ok(Some((mut upstream, early))) = opened else {
        return;
    };
    if !early.is_empty() && upstream.write_all(&early).await.is_err() {
        return;
    }
    let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
}

/// Whether `ip` is one of this machine's own addresses, any interface, v4 or
/// v6 (sandbox critic r2 M6: a listed name pointed at the host's global IPv6
/// reached services bound to `[::]`). The OS answers: a datagram socket
/// "connected" to an address takes that same address as its source only
/// when the address is this machine's (RFC 6724 rule 1). Nothing is sent.
fn own(ip: IpAddr) -> bool {
    let any = match ip {
        IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::UNSPECIFIED),
    };
    let source = UdpSocket::bind((any, 0)).and_then(|s| {
        s.connect((ip, 9))?;
        s.local_addr()
    });
    source.is_ok_and(|a| a.ip() == ip)
}

#[cfg(test)]
#[path = "tests/proxy_own.rs"]
mod own_tests;
#[cfg(test)]
#[path = "tests/proxy.rs"]
mod tests;
