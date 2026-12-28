//! Reaching a server on this computer without the waits a server elsewhere
//! needs (measured on Windows, 2026-12-25).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

/// Where `localhost` is, IPv4 first. Ollama, LM Studio and most others listen
/// there only, and a client that tries IPv6 first loses 300 ms on every new
/// connection. For `reqwest`'s `resolve_to_addrs`, which takes the port from the
/// address asked for.
pub const LOCALHOST: [SocketAddr; 2] = [
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
    SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 0),
];

/// How long to wait for a server to pick up. One on this computer does at once
/// or isn't running, and Windows takes two seconds to say the latter.
#[must_use]
pub fn connect_patience(url: &str) -> Duration {
    let host = url.split_once("://").map_or(url, |(_, rest)| rest);
    let here = ["localhost", "127.0.0.1", "[::1]"].iter().any(|name| {
        host.strip_prefix(name)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '/']))
    });
    Duration::from_millis(if here { 400 } else { 2_000 })
}

#[cfg(test)]
mod tests {
    use super::connect_patience;

    #[test]
    fn only_this_computer_is_given_up_on_quickly() {
        let quick = |url: &str| connect_patience(url).as_millis() < 1_000;
        for here in [
            "http://localhost:11434",
            "http://127.0.0.1/v1",
            "http://[::1]:80",
        ] {
            assert!(quick(here), "{here}");
        }
        for elsewhere in [
            "http://192.168.1.20:11434",
            "https://localhost.example.com",
            "https://api.example.com/localhost",
        ] {
            assert!(!quick(elsewhere), "{elsewhere}");
        }
    }
}
