//! Commands that ask a server on this computer. Split from `origin.rs`
//! (file-size rule).

use std::net::IpAddr;

/// Whether all that `command` fetches comes from this computer: `curl` to the
/// owner's own server. `reaches_out` judges the parts beside it.
///
/// ponytail: `curl` with these flags only, and nothing the shell works out
/// first. `irm` and `wget` go on by themselves where a server sends them.
pub(super) fn asks_this_computer(command: &str, reaches_out: fn(&str) -> bool) -> bool {
    // A backslash is fine in front of a quote, and nowhere else.
    if (command.replace("\\\"", "")).contains(['$', '`', '(', '\'', '^', '<', '>', '\\']) {
        return false;
    }
    let Some(parts) = parts(command) else {
        return false;
    };
    let (own, others): (Vec<_>, Vec<_>) = parts.into_iter().partition(|part| is_own(part));
    !own.is_empty() && !others.iter().any(|part| reaches_out(&part.join(" ")))
}

/// Whether an address in `command` (in small letters) is that of another
/// computer. A script that tries the owner's own server asks nobody else. The
/// name comes after the last `@`, and a port behind it, often one the script
/// works out: `localhost.example.com` and `localhost@example.com` are elsewhere.
pub(super) fn names_another(command: &str) -> bool {
    command.split("://").skip(1).any(|address| {
        let ends = |c: char| c.is_whitespace() || "/\\?#\"'`".contains(c);
        let server = address.split(ends).next().unwrap_or_default();
        let name = server.rsplit('@').next().unwrap_or_default();
        let mut here = ["localhost", "127.0.0.1", "[::1]"].into_iter();
        let port = here.find_map(|own| name.strip_prefix(own));
        !port.is_some_and(|port| port.is_empty() || port.starts_with(':'))
    })
}

/// The commands of a line, in words. `None`: a quote stays open.
fn parts(command: &str) -> Option<Vec<Vec<String>>> {
    let mut parts = vec![Vec::new()];
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        let ends = !quoted && (c.is_whitespace() || ";|&".contains(c));
        match c {
            '\\' if chars.peek() == Some(&'"') => {
                word.get_or_insert_default().extend(chars.next());
            }
            '"' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            _ if !ends => word.get_or_insert_default().push(c),
            _ => {
                parts.last_mut()?.extend(word.take());
                if !matches!(c, ' ' | '\t') {
                    parts.push(Vec::new());
                }
            }
        }
    }
    parts.last_mut()?.extend(word);
    (!quoted).then_some(parts)
}

fn is_own(part: &[String]) -> bool {
    let mut words = part.iter();
    let curl = |first: &String| ["curl", "curl.exe"].contains(&first.to_lowercase().as_str());
    if !words.next().is_some_and(curl) {
        return false;
    }
    let mut asked = false;
    while let Some(word) = words.next() {
        match takes_a_value(word) {
            Some(true) if words.next().is_none() => return false,
            Some(_) => {}
            None if is_here(word) => asked = true,
            None => return false,
        }
    }
    asked
}

/// Whether the next word belongs to this flag. `None`: not a flag known to
/// stay here, such as `-L` or `--proxy`.
fn takes_a_value(word: &str) -> Option<bool> {
    const ALONE: &str = "sSfiIvk";
    const VALUE: &str = "mwoXHd";
    match word {
        "--silent" | "--show-error" | "--fail" | "--include" | "--head" | "--verbose" => {
            Some(false)
        }
        "--max-time" | "--connect-timeout" | "--write-out" | "--output" | "--request"
        | "--header" | "--data" | "--data-raw" | "--json" => Some(true),
        // `-sSo nul`: several in one, the last may take a value.
        _ => {
            let letters = word.strip_prefix('-')?;
            let last = letters.chars().last()?;
            let before = &letters[..letters.len() - last.len_utf8()];
            let known = before.chars().all(|c| ALONE.contains(c));
            (known && (ALONE.contains(last) || VALUE.contains(last))).then(|| VALUE.contains(last))
        }
    }
}

fn is_here(address: &str) -> bool {
    let address = address.to_lowercase();
    let rest = ["http://", "https://"]
        .iter()
        .find_map(|s| address.strip_prefix(s));
    let server = (rest.unwrap_or(&address).split(['/', '?', '#']).next()).unwrap_or_default();
    let is_port = |port: &str| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit());
    let name = match server.rsplit_once(':') {
        Some((name, port)) if is_port(port) => name,
        _ => server,
    };
    let ip = name.trim_matches(['[', ']']).parse::<IpAddr>();
    name == "localhost" || ip.is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
#[path = "../tests/provenance_home.rs"]
mod tests;
