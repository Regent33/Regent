//! The proxy's allowlist, one entry at a time. Split from `sandbox_ops.rs`
//! (file-size rule).

use regent_sandbox::domain::allowlist::{is_valid_host, normalize_host};

/// One allowlist entry as the proxy reads it: `example.com`, or
/// `.example.com` (also written `*.example.com`) for every name under it;
/// an IP address only as itself.
pub(in crate::application::dispatcher) fn domain_entry(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    let (under, name) = match raw.strip_prefix("*.").or_else(|| raw.strip_prefix('.')) {
        Some(rest) => (true, normalize_host(rest)),
        None => (false, normalize_host(raw)),
    };
    let ip = name.parse::<std::net::IpAddr>().is_ok();
    if name.is_empty() || !is_valid_host(&name) || (under && ip) {
        return Err(format!(
            "'{raw}' isn't a domain: write example.com, or .example.com for every name under it"
        ));
    }
    Ok(if under { format!(".{name}") } else { name })
}

/// `list` with `entry` added once, or every spelling of it removed.
pub(in crate::application::dispatcher) fn edit_list(
    mut list: Vec<String>,
    entry: &str,
    add: bool,
) -> Vec<String> {
    let same = |d: &String| domain_entry(d).is_ok_and(|e| e == entry);
    if !add {
        list.retain(|d| !same(d));
    } else if !list.iter().any(same) {
        list.push(entry.to_owned());
    }
    list
}
