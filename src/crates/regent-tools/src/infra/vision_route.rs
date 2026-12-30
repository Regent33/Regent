//! Where a vision request goes and on which key: `REGENT_VISION_*` (or a
//! route of its own, like pointing's), and the key to try when that one is
//! refused. Split from `vision_analyze.rs` (file-size rule).

use super::vision_analyze::VISION;
use super::vision_plan::PLAN;
use regent_kernel::{introduction, key_var_for_host};

const DEFAULT_BASE_URL: &str = "https://openrouter.ai/api/v1";
/// Reads pictures, documents and videos when nothing else is chosen. One the
/// live list has (2026-12-30: 2.5 Flash was gone, so every call failed), at
/// that one's price.
pub(crate) const DEFAULT_MODEL: &str = "google/gemini-3.5-flash-lite";

/// A chat-completions POST to `base` with its key (a local server may have
/// none), and with what else its host wants to hear.
pub(crate) fn asked(client: &reqwest::Client, base: &str, key: &str) -> reqwest::RequestBuilder {
    let request = client.post(format!("{}/chat/completions", base.trim_end_matches('/')));
    let request = match key {
        "" => request,
        key => request.bearer_auth(key),
    };
    introduction(base, &std::process::id().to_string())
        .into_iter()
        .fold(request, |request, (name, value)| {
            request.header(name, value)
        })
}

/// Endpoint, model and key for `route`, from `env`. A route without its own
/// settings borrows the vision route's. One with its own endpoint never
/// borrows the vision key (it belongs to another host); it reads its own
/// `_API_KEY`, else the key issued for its host, else none (a local server).
/// The vision route still needs one.
pub(super) fn route_settings(
    route: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(String, String, String), String> {
    let own = |name: &str| env(&format!("{route}_{name}"));
    let vision = |name: &str| env(&format!("{VISION}_{name}"));
    let model = own("MODEL")
        .or_else(|| vision("MODEL"))
        .unwrap_or_else(|| DEFAULT_MODEL.to_owned());
    if route != VISION
        && let Some(base) = own("BASE_URL")
    {
        let key = own("API_KEY")
            .or_else(|| key_var_for_host(&base).and_then(&env))
            .unwrap_or_default();
        return Ok((base, model, key));
    }
    let (base, key) = vision_endpoint("vision_analyze", &env)?;
    Ok((base, model, key))
}

/// The vision endpoint and its key, for every caller of the vision settings
/// (`vision_analyze`, `video_analyze`, the direct PDF read). The vision key
/// belongs to the base it was set with. With no base set, requests go to
/// OpenRouter on OpenRouter's own key, and a vision key set without its base is
/// refused rather than sent to a host it may not be for (A5; critic N1),
/// unless it is plainly an OpenRouter key (a second account's, critic K5).
pub(super) fn vision_endpoint(
    tool: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Result<(String, String), String> {
    let own_var = format!("{VISION}_API_KEY");
    // ponytail: a prefix check, OpenRouter only (its keys start `sk-or-`);
    // other hosts' keys carry no reliable prefix, so a lone one is refused.
    // Upgrade path: a per-host prefix table if another host's lone key matters.
    let foreign = |key: String| !key.trim().starts_with("sk-or-");
    let base = match env(&format!("{VISION}_BASE_URL")) {
        Some(base) => base,
        None if env(&own_var).is_some_and(foreign) => {
            return Err(format!(
                "{tool}: {own_var} is set but {VISION}_BASE_URL is not, so the key's host is \
                 unknown. Set {VISION}_BASE_URL to the endpoint the key was issued for, or \
                 remove {own_var} to use OPENROUTER_API_KEY"
            ));
        }
        None => DEFAULT_BASE_URL.to_owned(),
    };
    if base == PLAN && tool != "vision_analyze" {
        return Err(format!(
            "{tool} doesn't work on a ChatGPT plan. Pick a picture model that has an API key \
             in Settings, on the Model page"
        ));
    }
    if base == PLAN || env(&own_var).is_none() && is_own_server(&base) {
        return Ok((base, String::new()));
    }
    let key = route_key(tool, &own_var, &base, &env)?;
    Ok((base, key))
}

/// A model server you run (Ollama, LM Studio): it is on this machine or the
/// local network and needs no key.
// ponytail: `localhost` or an address. A server reached by a LAN name still
// needs REGENT_VISION_API_KEY set to anything; resolve names if that matters.
fn is_own_server(base: &str) -> bool {
    reqwest::Url::parse(base.trim()).is_ok_and(|url| {
        url.host_str().is_some_and(|host| {
            let host = host.trim_matches(['[', ']']);
            host == "localhost" || host.parse().is_ok_and(|ip| super::net::is_blocked_ip(&ip))
        })
    })
}

/// The key for a request to `base`: `own_var` (written by routing, or set for
/// a custom endpoint), else the key issued for `base`'s own host. Never a
/// generic key that may belong to another provider. The error names the exact
/// var to set.
pub(super) fn route_key(
    tool: &str,
    own_var: &str,
    base: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Result<String, String> {
    if let Some(key) = env(own_var) {
        return Ok(key);
    }
    let var = key_var_for_host(base).unwrap_or(own_var);
    env(var).ok_or_else(|| format!("{tool} needs an API key — set {var}"))
}

pub(super) fn nonempty_env(var: &str) -> Option<String> {
    std::env::var(var).ok().filter(|s| !s.trim().is_empty())
}

/// A refusal another key might not get: bad, forbidden, out of credit or
/// limited (`call_vision` errors read "HTTP <status>: …").
pub(super) fn refused(error: &str) -> bool {
    ["HTTP 401", "HTTP 402", "HTTP 403", "HTTP 429"]
        .iter()
        .any(|code| error.starts_with(code))
}

/// The provider's own key, when it differs from the one refused. A separate
/// `REGENT_VISION_API_KEY` on another OpenRouter account ran out of credit
/// while the chat key had plenty, and screen reads stopped (owner,
/// 2026-10-20). ponytail: OpenRouter only (`OPENROUTER_API_KEY`); other
/// hosts when a second vision key for them turns up.
pub(super) fn other_key(
    base: &str,
    key: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    // The host a request reaches, not a substring of the URL.
    if key_var_for_host(base) != Some("OPENROUTER_API_KEY") {
        return None;
    }
    env("OPENROUTER_API_KEY").filter(|other| other.trim() != key.trim())
}

/// A key's last four characters, as Regent shows keys everywhere.
pub(super) fn tail(key: &str) -> String {
    let chars: Vec<char> = key.trim().chars().collect();
    chars[chars.len().saturating_sub(4)..].iter().collect()
}

#[cfg(test)]
#[path = "tests/vision_route.rs"]
mod tests;
