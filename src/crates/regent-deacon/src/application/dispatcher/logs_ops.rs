//! `logs.tail`: Regent's own log files, for the workspace Output panel and
//! Settings, Logs.
//!
//! Read-only and fixed to `$REGENT_HOME/logs/`: a request names one of three
//! logs and a day, never a path, so this cannot be turned into a general file
//! reader by asking nicely. The engine's lines are redacted on their way to disk
//! (`infra::logging`); every line is once more on its way out, since the voice
//! server and the gateway write their files themselves.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, ok_response};
use serde_json::{Value, json};
use std::path::Path;

/// How many lines a tail returns at most. Enough to cover a turn's worth of
/// activity; small enough that the panel is not asked to render a 100MB file.
const MAX_LINES: usize = 2_000;
const DEFAULT_LINES: usize = 500;
/// The engine writes a file a day; the other two keep one each.
const DAILY: &str = "regent.log.";
const LOGS: [(&str, &str); 3] = [
    ("voice", "voice-server.log"),
    ("gateway", "gateway.log"),
    ("cli", "cli.log"),
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Info,
    Warn,
    Error,
}

/// `2026-12-26T08:01:08.5+08:00  INFO some::module: text`. What has no such
/// start belongs to the line above it.
fn is_dated(line: &str) -> bool {
    let b = line.as_bytes();
    b.len() > 20 && b[4] == b'-' && b[10] == b'T' && b[0].is_ascii_digit()
}

fn level_of(entry: &str) -> Level {
    if is_dated(entry) {
        return match entry.split_whitespace().nth(1) {
            Some("ERROR") => Level::Error,
            Some("WARN") => Level::Warn,
            _ => Level::Info,
        };
    }
    let said = entry.to_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| said.contains(w));
    if any(&["error", "failed", "panicked"]) {
        Level::Error
    } else if any(&["warn", "did not", "could not"]) {
        Level::Warn
    } else {
        Level::Info
    }
}

/// The newest `limit` lines of what is at least `least` and has `query` in it,
/// oldest first, and whether older ones were left out.
fn found<'a>(text: &'a str, least: Level, query: &str, limit: usize) -> (Vec<&'a str>, bool) {
    let query = query.to_lowercase();
    let mut entries: Vec<Vec<&str>> = Vec::new();
    let dated = text.lines().any(is_dated);
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match entries.last_mut() {
            Some(entry) if dated && !is_dated(line) => entry.push(line),
            _ => entries.push(vec![line]),
        }
    }
    entries.retain(|entry| {
        level_of(entry[0]) >= least
            && (query.is_empty() || entry.iter().any(|l| l.to_lowercase().contains(&query)))
    });
    let lines: Vec<&str> = entries.into_iter().flatten().collect();
    let start = lines.len().saturating_sub(limit);
    (lines[start..].to_vec(), start > 0)
}

impl Dispatcher {
    /// `logs.tail { limit?, log?, day?, level?, query? }` → `{ path, lines,
    /// more, logs, days }`. `log` is `engine` (default), `voice` or `gateway`;
    /// `day` (`2026-12-26`) picks an older engine log; `level` is the least to
    /// show, `warn` or `error`, or `safety` for who allowed and changed what;
    /// `more` says older lines were left out.
    ///
    /// A missing file is `{ lines: [] }`, not an error: on a fresh install
    /// nothing has been logged yet, and an error there would render as a broken
    /// panel rather than an empty one.
    pub(super) async fn logs_tail(&self, req: RpcRequest) {
        let word = |name: &str| req.params.get(name).and_then(Value::as_str).unwrap_or("");
        let limit = req.params.get("limit").and_then(Value::as_u64);
        let limit = limit
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(DEFAULT_LINES)
            .clamp(1, MAX_LINES);
        let least = match word("level") {
            "error" => Level::Error,
            "warn" => Level::Warn,
            _ => Level::Info,
        };

        let dir = crate::application::http_serve::regent_home().join("logs");
        let names = file_names(&dir).await;
        let days: Vec<&str> = names.iter().filter_map(|n| n.strip_prefix(DAILY)).collect();
        let kept = LOGS
            .iter()
            .filter(|(_, file)| names.iter().any(|n| n == file));
        let logs: Vec<&str> = std::iter::once("engine")
            .chain(kept.map(|(log, _)| *log))
            .collect();
        // Only a name that was listed is opened.
        let file = match LOGS.iter().find(|(log, _)| *log == word("log")) {
            Some((log, file)) => logs.contains(log).then(|| (*file).to_owned()),
            None if days.contains(&word("day")) => Some(format!("{DAILY}{}", word("day"))),
            None => days.first().map(|newest| format!("{DAILY}{newest}")),
        };
        let path = file.map(|file| dir.join(file));
        let text = match &path {
            Some(path) => tokio::fs::read(path).await.unwrap_or_default(),
            None => Vec::new(),
        };
        let text = String::from_utf8_lossy(&text);
        let safety: String = match word("level") {
            "safety" => (text
                .lines()
                .filter(|line| line.contains(regent_tools::SAFETY)))
            .flat_map(|line| [line, "\n"])
            .collect(),
            _ => String::new(),
        };
        let text = match word("level") {
            "safety" => safety.as_str(),
            _ => &text,
        };
        let (lines, more) = found(text, least, word("query"), limit);
        let lines: Vec<String> = lines
            .into_iter()
            .map(regent_kernel::redact_secrets)
            .collect();
        let body = json!({
            "path": path.map(|path| path.display().to_string()),
            "lines": lines, "more": more, "logs": logs, "days": days,
        });
        self.send(ok_response(req.id, body));
    }
}

/// The files in `dir`, newest engine log first: their names sort by date, and
/// an mtime sort would bring up an old one that something else touched.
async fn file_names(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(mut entries) = tokio::fs::read_dir(dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
2026-12-26T08:01:08.5+08:00  INFO regent_agent::turn: it began\n\n\
2026-12-26T08:01:09.5+08:00 ERROR regent_tools::shell: it broke\n  at line 4\n\
2026-12-26T08:01:10.5+08:00  WARN regent_tools::error: slow, but done\n";

    fn seen(text: &str, least: Level, query: &str, limit: usize) -> (Vec<String>, bool) {
        let (lines, more) = found(text, least, query, limit);
        (lines.into_iter().map(str::to_owned).collect(), more)
    }

    #[test]
    fn the_newest_lines_come_in_order_and_say_when_there_are_more() {
        assert_eq!(seen("a\nb\n\n\nc\nd\n", Level::Info, "", 2).0, ["c", "d"]);
        assert!(seen("a\nb\nc\n", Level::Info, "", 2).1);
        assert_eq!(
            seen("a\nb\n", Level::Info, "", 9),
            (vec!["a".into(), "b".into()], false)
        );
        assert!(seen("", Level::Info, "", 9).0.is_empty());
    }

    #[test]
    fn a_level_and_a_word_find_whole_entries() {
        let (errors, _) = seen(LOG, Level::Error, "", 9);
        // What follows an entry without a time is part of it; a module that is
        // called "error" is not one.
        assert_eq!(errors.len(), 2);
        assert!(errors[0].ends_with("it broke") && errors[1].contains("line 4"));
        assert_eq!(seen(LOG, Level::Warn, "", 9).0.len(), 3);
        // Found by its second line.
        assert_eq!(seen(LOG, Level::Info, "LINE 4", 9).0.len(), 2);
        assert!(seen(LOG, Level::Error, "slow", 9).0.is_empty());
        // The voice server writes no times: each line stands alone.
        let voice = "[asr] NVIDIA did not respond in time\n[turn] asr=0.98s\n";
        assert_eq!(seen(voice, Level::Warn, "", 9).0.len(), 1);
    }

    #[tokio::test]
    async fn the_newest_log_comes_first_by_name() {
        let dir = tempfile::tempdir().unwrap();
        for day in ["2026-07-28", "2026-07-30", "2026-07-29"] {
            std::fs::write(dir.path().join(format!("{DAILY}{day}")), b"x").unwrap();
        }
        assert_eq!(file_names(dir.path()).await[0], "regent.log.2026-07-30");
        assert!(file_names(Path::new("no/such/dir")).await.is_empty());
    }
}
