//! Shared network helper: an SSRF-guarded HTTP GET used by both `web_fetch`
//! (text) and `vision_analyze` (image bytes). Redirects are followed manually
//! so every hop is re-validated against a private-IP denylist (loopback /
//! private / link-local incl. cloud metadata 169.254.169.254 / ULA /
//! unspecified / CGNAT); the body is read under a byte cap (memory-DoS guard).
//!
//! One implementation so the SSRF policy can never diverge between callers.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

const MAX_REDIRECTS: usize = 5;

/// GET `url` with an SSRF guard, returning `(status, body)` with the body
/// capped at `max_bytes`. Each redirect hop is re-validated; `timeout_secs`
/// bounds the whole request. The connection is pinned to the exact IP that
/// was validated (via `.resolve()`), so a host can't pass validation on one
/// DNS answer and connect to a private one on the next (DNS rebinding).
pub async fn guarded_get_bytes(
    url_str: &str,
    max_bytes: usize,
    timeout_secs: u64,
) -> Result<(u16, Vec<u8>), String> {
    refuse_own_key(url_str)?;
    let mut current = reqwest::Url::parse(url_str).map_err(|e| format!("bad url: {e}"))?;
    for _ in 0..=MAX_REDIRECTS {
        let validated_ip = validate_public_url(&current).await?;
        let host = current.host_str().ok_or("url has no host")?;
        let port = current.port_or_known_default().unwrap_or(80);
        // Per-hop client: `.resolve` pins host → validated IP for the connect
        // while SNI/Host headers keep the hostname (HTTPS still verifies).
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .user_agent("regent/0.1 (+https://github.com/regent)")
            .redirect(reqwest::redirect::Policy::none())
            .resolve(host, SocketAddr::new(validated_ip, port))
            .build()
            .map_err(|e| format!("http client error: {e}"))?;
        let resp = client
            .get(current.clone())
            .send()
            .await
            .map_err(|e| format!("fetch failed: {e}"))?;
        let status = resp.status();
        if status.is_redirection() {
            let location = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or("redirect without a Location header")?;
            current = current
                .join(location)
                .map_err(|e| format!("bad redirect: {e}"))?;
            continue;
        }
        let body = read_capped(resp, max_bytes).await?;
        return Ok((status.as_u16(), body));
    }
    Err("too many redirects".into())
}

/// Whoever runs a site reads the whole address, and a web page can talk the
/// model into writing one. None of Regent's own keys belongs in it.
pub(crate) fn refuse_own_key(url: &str) -> Result<(), String> {
    if regent_kernel::holds_own_key(url) {
        return Err("this address contains one of the user's keys, so it was not opened".into());
    }
    Ok(())
}

/// Reject anything but http(s) to a host that resolves only to public IPs.
/// Returns the validated address so the caller can pin the connection to it.
pub async fn validate_public_url(url: &reqwest::Url) -> Result<IpAddr, String> {
    let scheme = url.scheme();
    if scheme != "http" && scheme != "https" {
        return Err("only http(s) URLs are allowed".into());
    }
    let addrs = addresses(url).await?;
    if let Some(ip) = addrs.iter().find(|ip| is_blocked_ip(ip)) {
        return Err(format!("refusing to reach internal/private address ({ip})"));
    }
    addrs
        .first()
        .copied()
        .ok_or_else(|| "host did not resolve".into())
}

/// Where `url` leads. `Url` has read odd spellings (`0x7f.1`, `2130706433`) as
/// the numbers they are; an IPv6 one still stands in its brackets.
async fn addresses(url: &reqwest::Url) -> Result<Vec<IpAddr>, String> {
    let host = url.host_str().ok_or("url has no host")?;
    if let Ok(ip) = host.trim_matches(['[', ']']).parse::<IpAddr>() {
        return Ok(vec![ip]);
    }
    let port = url.port_or_known_default().unwrap_or(80);
    let found = tokio::net::lookup_host((host, port)).await;
    let found = found.map_err(|e| format!("cannot resolve host: {e}"))?;
    Ok(found.map(|s| s.ip()).collect())
}

/// Whether `url` leads into the home network or to this computer, or may do so:
/// a name that takes too long to look up. One that isn't there leads nowhere.
pub(crate) async fn leads_home(url: &reqwest::Url) -> bool {
    match tokio::time::timeout(Duration::from_secs(4), addresses(url)).await {
        Ok(found) => found.is_ok_and(|ips| ips.iter().any(is_blocked_ip)),
        Err(_) => true,
    }
}

/// True if `ip` is not a public, routable address (SSRF denylist).
pub fn is_blocked_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local() // 169.254.0.0/16 — incl. cloud metadata
                || v4.is_unspecified()
                || v4.octets()[0] >= 224 // multicast, reserved, broadcast
                || v4.is_documentation()
                || v4.octets()[0] == 0 // 0.0.0.0/8
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xc0) == 64) // 100.64/10 CGNAT
        }
        IpAddr::V6(v6) => {
            // 64:ff9b::/96 is an IPv4 address behind a translator (NAT64).
            if let [0x64, 0xff9b, 0, 0, 0, 0, high, low] = v6.segments() {
                let v4 = Ipv4Addr::from((u32::from(high) << 16) | u32::from(low));
                return is_blocked_ip(&IpAddr::V4(v4));
            }
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (v6.segments()[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
                || (v6.octets()[0] & 0xfe) == 0xfc       // unique-local fc00::/7
                || v6.to_ipv4().is_some_and(|m| is_blocked_ip(&IpAddr::V4(m)))
        }
    }
}

/// Read a response body, stopping at `max_bytes` (memory-DoS guard).
pub async fn read_capped(mut resp: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>, String> {
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("read failed: {e}"))?
    {
        buf.extend_from_slice(&chunk);
        if buf.len() >= max_bytes {
            buf.truncate(max_bytes);
            break;
        }
    }
    Ok(buf)
}

/// `error` and each cause under it: reqwest's own text ("error sending
/// request for url") hides whether it was a reset, TLS or a timeout.
pub(crate) fn with_causes(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(next) = cause {
        text = format!("{text}: {next}");
        cause = next.source();
    }
    text
}

#[cfg(test)]
#[path = "tests/net.rs"]
mod tests;
