//! A report the user can attach to a bug report: the App's twin of
//! `regent debug` (regent-cli, debugCommand.ts). Same contents, in one text
//! file. It is only written to disk; nothing here sends it.

use std::path::{Path, PathBuf};

const HIDDEN: &str = "***redacted***";

/// Words that name a secret, then the places where one can stand under any
/// name: a connector's command line, environment and headers, a webhook's
/// address. Hiding too much costs nothing here.
const SECRET_WORDS: &[&str] = &[
    "key",
    "token",
    "secret",
    "password",
    "passwd",
    "auth",
    "credential",
    "cookie",
    "args",
    "env",
    "header",
    "webhook",
];

/// Bug trackers refuse huge files; the newest part of a log is the useful one.
const LOG_BYTES: usize = 2_000_000;

/// Write the report under `home/debug` and return where it is.
pub(crate) fn save(home: &Path, webview: &str, now: &str) -> Result<PathBuf, String> {
    let mut text = format!(
        "Regent report for a bug report\n\n\
         Inside: this computer's system details, config.yaml with secret values hidden, \
         and Regent's last three daily logs.\n\
         Left out: .env (keys) and state.db (conversations and memory).\n\
         The logs can name files, folders and websites. Read them before you share this.\n\n\
         == system ==\n\
         Regent App {}\ngenerated   {now}\nplatform    {} {}\nweb view    {webview}\nREGENT_HOME {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        home.display(),
    );
    if let Ok(config) = std::fs::read_to_string(home.join("config.yaml")) {
        text += &format!(
            "\n== config.yaml, secrets hidden ==\n{}",
            hide_secrets(&config)
        );
    }
    for path in newest_logs(&home.join("logs")) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let log = std::fs::read(&path).unwrap_or_default();
        let log = without_answers(&String::from_utf8_lossy(&log));
        text += &format!("\n== {name} ==\n{}", newest_part(&log));
    }

    let dir = home.join("debug");
    let stamp = now.trim_end_matches(" UTC").replace([' ', ':'], "-");
    let path = dir.join(format!("regent-report-{stamp}.txt"));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The three newest `regent.log.<date>` files, oldest first.
fn newest_logs(dir: &Path) -> Vec<PathBuf> {
    let mut logs: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("regent.log"))
        .map(|e| e.path())
        .collect();
    logs.sort();
    logs.split_off(logs.len().saturating_sub(3))
}

/// The engine masks keys on the way into its log, but older ones wrote a
/// scheduled job's whole answer there (`summary`), and what was learned from a
/// chat (`outcome`), each as the last field of one line.
fn without_answers(log: &str) -> String {
    log.lines()
        .map(|line| {
            let words = [" summary=", " outcome="];
            match words.iter().filter_map(|word| line.find(word)).min() {
                Some(at) => format!("{} (left out)\n", &line[..at]),
                None => format!("{line}\n"),
            }
        })
        .collect()
}

fn newest_part(log: &str) -> &str {
    let mut from = log.len().saturating_sub(LOG_BYTES);
    while !log.is_char_boundary(from) {
        from += 1;
    }
    &log[from..]
}

/// config.yaml for a stranger's eyes: a line that names a secret loses its
/// value, and so does everything nested under it (lists, multi-line text).
fn hide_secrets(yaml: &str) -> String {
    let mut out = String::new();
    let mut under: Option<usize> = None;
    for line in yaml.lines() {
        let body = line.trim_start();
        let indent = line.len() - body.len();
        if under.is_some_and(|at| {
            body.is_empty() || indent > at || (indent == at && body.starts_with("- "))
        }) {
            continue;
        }
        under = None;
        let lower = line.to_ascii_lowercase();
        let word = SECRET_WORDS
            .iter()
            .filter_map(|w| lower.find(w).map(|at| at + w.len()))
            .min();
        if let Some(end) = word {
            let end = line[end..].find([':', '=']).map_or(end, |at| end + at + 1);
            out += &format!("{} {HIDDEN}\n", &line[..end]);
            under = Some(indent);
        } else {
            out += &format!("{}\n", hide_login(line));
        }
    }
    out
}

/// `https://name:password@host` without the name and password.
fn hide_login(line: &str) -> String {
    let Some((scheme, rest)) = line.split_once("://") else {
        return line.into();
    };
    let host = rest.find('/').unwrap_or(rest.len());
    match rest[..host].rfind('@') {
        Some(at) => format!("{scheme}://{HIDDEN}{}", &rest[at..]),
        None => line.into(),
    }
}

#[cfg(test)]
#[path = "tests/diagnostics.rs"]
mod tests;
