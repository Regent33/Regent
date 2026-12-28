//! The settings in `$REGENT_HOME/.env` as a process's environment. The App and
//! the terminal put them there for the engine they start; the gateway has nobody
//! who does it for him, whoever started it.

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

/// The variables this process was really started with, `.env`'s left out.
static OUTSIDE: OnceLock<HashSet<String>> = OnceLock::new();

/// What a program this engine starts must not get from it. A value out of
/// `.env` may have been changed or taken out since (a switch that lets
/// everybody in, say), so the other program reads the file itself; the way to
/// a model for pictures is worked out by each engine from its own settings.
#[must_use]
pub fn not_for_a_child() -> Vec<String> {
    const OWN: [&str; 6] = [
        "REGENT_VISION_AUTO",
        "REGENT_VISION_POINT_BASE_URL",
        "REGENT_VISION_POINT_API_KEY",
        "REGENT_VISION_POINT_MODEL",
        "REGENT_DRAWS",
        "REGENT_NOW",
    ];
    let outside = OUTSIDE.get();
    let ours = |name: &String| {
        OWN.contains(&name.as_str()) || outside.is_some_and(|names| !names.contains(name))
    };
    names().filter(ours).collect()
}

fn names() -> impl Iterator<Item = String> {
    std::env::vars_os().filter_map(|(name, _)| name.into_string().ok())
}

fn read(home: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(home.join(".env")).unwrap_or_default();
    parse(&text)
}

fn parse(text: &str) -> Vec<(String, String)> {
    let lines = regent_kernel::strip_bom(text).lines().map(str::trim);
    lines
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.trim(), value.trim().trim_matches('"')))
        .filter(|(name, value)| !name.is_empty() && !value.contains('\0'))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

/// Notes what this process was started with. Call it before anything changes
/// the environment.
pub fn remember(home: &Path) {
    let file = read(home);
    let same = |name: &String| {
        let now = std::env::var(name).ok();
        file.iter()
            .any(|(n, value)| n == name && Some(value) == now.as_ref())
    };
    let _ = OUTSIDE.set(names().filter(|name| !same(name)).collect());
}

/// Puts what `.env` has, and the environment hasn't, into the environment.
///
/// # Safety
/// Call it first thing in `main`, before any other thread runs.
pub unsafe fn merge(home: &Path) {
    for (name, value) in read(home) {
        if name != "REGENT_HOME" && std::env::var_os(&name).is_none() {
            // SAFETY: the caller promises that nothing else runs yet.
            unsafe { std::env::set_var(name, value) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn the_file_is_read_as_the_app_and_the_terminal_read_it() {
        let text = "\u{feff}FIRST=1\n# NOT=this\n\n TWO = \"two words\" \nno equals\nTHREE=a=b\n";
        let pairs = parse(text);
        let pairs: Vec<_> = pairs
            .iter()
            .map(|(n, v)| (n.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [("FIRST", "1"), ("TWO", "two words"), ("THREE", "a=b")]
        );
    }
}
