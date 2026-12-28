//! The network allowlist: which hosts the proxy may connect to.
//!
//! Matching rules (deny by default):
//! - `example.com` allows that host and nothing below it;
//! - `.example.com` (or `*.example.com`) allows names under it, at any depth,
//!   but not `example.com` itself: list both to get both;
//! - an IP literal is allowed only when that exact address is listed.

use std::collections::HashSet;
use std::net::IpAddr;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Allowlist {
    hosts: HashSet<String>,
    /// Entries written `.example.com`, dot included.
    suffixes: Vec<String>,
    ips: HashSet<IpAddr>,
}

impl Allowlist {
    /// Entries that are not a valid host or address are skipped: they could
    /// never match anyway.
    pub fn new<S: AsRef<str>>(entries: impl IntoIterator<Item = S>) -> Self {
        let mut list = Self::default();
        for entry in entries {
            let entry = entry.as_ref().trim();
            let entry = match entry.strip_prefix("*.") {
                Some(rest) => format!(".{rest}"),
                None => entry.to_string(),
            };
            let (dotted, name) = match entry.strip_prefix('.') {
                Some(rest) => (true, normalize_host(rest)),
                None => (false, normalize_host(&entry)),
            };
            if let Ok(ip) = name.parse::<IpAddr>() {
                if !dotted {
                    list.ips.insert(ip.to_canonical());
                }
            } else if is_valid_host(&name) && dotted {
                list.suffixes.push(format!(".{name}"));
            } else if is_valid_host(&name) {
                list.hosts.insert(name);
            }
        }
        list
    }

    pub fn allows(&self, host: &str) -> bool {
        let host = normalize_host(host);
        if !is_valid_host(&host) {
            return false;
        }
        if let Ok(ip) = host.parse::<IpAddr>() {
            return self.ips.contains(&ip.to_canonical());
        }
        self.hosts.contains(&host)
            || self
                .suffixes
                .iter()
                .any(|s| host.ends_with(s.as_str()) && host.len() > s.len())
    }
}

impl Allowlist {
    /// Whether this exact address is listed (any spelling of it).
    pub fn lists_ip(&self, ip: IpAddr) -> bool {
        self.ips.contains(&ip.to_canonical())
    }
}

/// Whether the proxy may connect to `ip` for a listed name (sandbox critic
/// I8): not loopback, link-local (169.254/16 holds cloud metadata), private,
/// unique-local, shared (100.64/10), unspecified, broadcast, multicast,
/// documentation or reserved, nor NAT64 (`64:ff9b::/96`, `64:ff9b:1::/48`)
/// or 6to4 (`2002::/16`), which carry an IPv4 address a gateway may turn
/// into a private one (sandbox critic r2 M6). Anything else needs the
/// address listed itself. The machine's own addresses are the proxy's to
/// refuse: only the OS knows them.
pub fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(a) => {
            let [first, second, ..] = a.octets();
            !(a.is_loopback()
                || a.is_private()
                || a.is_link_local()
                || a.is_unspecified()
                || a.is_broadcast()
                || a.is_multicast()
                || a.is_documentation()
                || first == 0
                || first >= 240
                || (first == 100 && second & 0xC0 == 64))
        }
        IpAddr::V6(a) => {
            let [top, second, ..] = a.segments();
            !(a.is_loopback()
                || a.is_unspecified()
                || a.is_multicast()
                || top & 0xFE00 == 0xFC00
                || top & 0xFFC0 == 0xFE80
                || top & 0xFFC0 == 0xFEC0
                // Both NAT64 prefixes lie in 64:ff9b::/32.
                || (top, second) == (0x0064, 0xFF9B)
                || top == 0x2002)
        }
    }
}

/// The form hosts are compared and logged in: lowercase, no brackets round an
/// IPv6 address, no trailing root dot.
pub fn normalize_host(host: &str) -> String {
    let host = host.trim();
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    let host = host.strip_suffix('.').unwrap_or(host);
    host.to_ascii_lowercase()
}

/// Whether `host` is an IP literal or a plain DNS name (letters, digits, `-`,
/// `_`, non-empty labels of at most 63 bytes, 253 in all). Anything else is
/// malformed and never matches.
pub fn is_valid_host(host: &str) -> bool {
    if host.parse::<IpAddr>().is_ok() {
        return true;
    }
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

#[cfg(test)]
#[path = "tests/allowlist.rs"]
mod tests;
