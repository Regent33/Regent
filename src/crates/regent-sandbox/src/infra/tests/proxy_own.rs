//! Sandbox critic r2 M6: this machine's own addresses are refused for a
//! listed name, even one that counts as public (a global IPv6 would reach a
//! service bound to `[::]`). The OS is asked; no DNS server, nothing sent.

use super::tests::http_connect;
use super::*;
use std::net::{IpAddr, ToSocketAddrs};

/// What this machine's own name resolves to (Windows answers it from its
/// interfaces), minus link-local IPv6, which needs a scope to be dialled.
fn named_addresses(name: &str) -> Vec<IpAddr> {
    let Ok(addrs) = (name, 0).to_socket_addrs() else {
        return Vec::new();
    };
    let link_local =
        |ip: &IpAddr| matches!(ip, IpAddr::V6(v) if v.segments()[0] & 0xFFC0 == 0xFE80);
    addrs.map(|a| a.ip()).filter(|ip| !link_local(ip)).collect()
}

#[test]
fn the_machines_own_addresses_are_its_own() {
    let mut mine = vec![IpAddr::from([127, 0, 0, 1])];
    if let Ok(name) = std::env::var("COMPUTERNAME") {
        mine.extend(named_addresses(&name));
    }
    for ip in mine {
        assert!(own(ip), "{ip} is this machine's");
    }
    for other in ["192.0.2.1", "8.8.8.8", "2001:db8::1"] {
        assert!(!own(other.parse().unwrap()), "{other} is not");
    }
}

#[tokio::test]
async fn a_listed_name_resolving_to_the_machine_itself_is_refused() {
    let Ok(name) = std::env::var("COMPUTERNAME") else {
        return eprintln!("skipped: no COMPUTERNAME to resolve");
    };
    let name = name.to_ascii_lowercase();
    let p = Proxy::start(Allowlist::new([name.as_str()])).await.unwrap();
    // Nothing listens on this port: a dial would answer 502, a refusal 403.
    let (status, _) = http_connect(&p, &format!("{name}:9")).await;
    assert!(status.contains("403"), "{name}: {status}");
    assert_eq!(p.blocked().len(), 1, "{:?}", p.blocked());
}
