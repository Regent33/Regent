//! Which hosts a Gatekeeper route may name.

/// A key may ride `https` anywhere, or plain `http` only to this machine. The
/// HTTP layer re-checks with a real URL parser before sending; this is the
/// write-time gate, so it errs on refusing (userinfo, spaces, odd schemes).
pub(super) fn is_https_or_loopback(url: &str) -> bool {
    host(url).is_some_and(|(secure, host)| secure || is_this_computer(&host))
}

/// Only this computer: what a `local` route may name.
pub(super) fn is_loopback(url: &str) -> bool {
    host(url).is_some_and(|(_, host)| is_this_computer(&host))
}

fn is_this_computer(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

/// Whether `url` is `https`, and the host it names. `None` for anything odd.
fn host(url: &str) -> Option<(bool, String)> {
    let lower = url.to_ascii_lowercase();
    let (secure, rest) = match (
        lower.strip_prefix("https://"),
        lower.strip_prefix("http://"),
    ) {
        (Some(rest), _) => (true, rest),
        (None, Some(rest)) => (false, rest),
        _ => return None,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains(['@', ' ', '\\']) {
        return None;
    }
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or_default(),
        None => authority.split(':').next().unwrap_or_default(),
    };
    Some((secure, host.to_owned()))
}
