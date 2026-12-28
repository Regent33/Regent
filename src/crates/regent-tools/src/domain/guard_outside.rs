//! Commands that are nobody's business to stop on an ordinary day, and are
//! once Regent has read something from outside: a page may be what wants them.
//! They delete, or they send something out. `guard` asks about the rest.

use regex::RegexSet;
use std::sync::OnceLock;

const PATTERNS: &[(&str, &str)] = &[
    (
        r"(?im)(^|[;&|({\n]|\b(then|do|xargs|sudo|cmd(\.exe)?\s+/[ck])\s)\s*(rm|del|erase|rmdir|rd|ri|unlink|shred|remove-item|clear-content|clear-recyclebin)\b",
        "deletes files",
    ),
    (
        r"(?i)\bfind\b[^\n|;]*\s-delete\b|\bgit\s+rm\b",
        "deletes files",
    ),
    (
        r"(?i)\b(file|directory)\]::delete\b|\bos\.(remove|unlink|rmdir)\b|\bshutil\.rmtree\b|\brm(dir)?sync\b|\bunlinksync\b",
        "deletes files",
    ),
    (
        r"\b[cC][uU][rR][lL]\b[^\n]*\s(-F|--form(-string)?|-d|--data(-\w+)?|--json|-T|--upload-file|-X\s*\W?(?i:post|put|patch|delete)|--request\s+\W?(?i:post|put|patch|delete))\b",
        "sends something out",
    ),
    (
        r"(?i)\bwget\b[^\n]*\s--(post-(data|file)|body-(data|file)|method)\b",
        "sends something out",
    ),
    (
        r"(?i)\b(irm|iwr|invoke-(restmethod|webrequest))\b[^\n]*\s-(body|infile|form|method\s+\W?(post|put|patch|delete))\b",
        "sends something out",
    ),
    (
        r"(?i)\b(scp|sftp|rsync|tftp|ncat|netcat|telnet|rclone|send-mailmessage|start-bitstransfer)\s|(^|[;&|\s])(nc|ftp)\s",
        "sends something out",
    ),
    (
        r"(?i)\bupload(string|file|data|values)(async)?\b|\bhttpclient\b|\brequests\.(post|put|patch)\b|/dev/tcp/",
        "sends something out",
    ),
    (
        r"(?i)\bgh\s+(gist|release|secret|issue|pr)\s+(create|upload|set|comment|edit)\b|\bgh\s+api\b[^\n]*\s(-f|--field|--raw-field|--input|-X)\b|\bgit\s+(push|remote\s+(add|set-url))\b|\b(npm|cargo)\s+publish\b",
        "sends something out",
    ),
    // An address filled in from a file, a variable or another command.
    (
        r#"(?i)://[^\s"']*(\$[({a-z]|%[a-z_][a-z0-9_]*%|`)"#,
        "sends something out in an address",
    ),
];

/// Why `command` is asked about after something from outside was read, or
/// `None` when it neither deletes nor sends.
#[must_use]
pub fn deletes_or_sends(command: &str) -> Option<&'static str> {
    static SET: OnceLock<RegexSet> = OnceLock::new();
    let set = SET.get_or_init(|| {
        RegexSet::new(PATTERNS.iter().map(|(p, _)| *p)).expect("the patterns compile")
    });
    let found = |text: &str| set.matches(text).iter().next();
    found(command)
        .or_else(|| found(&super::guard::as_the_shell_reads_it(command)))
        .map(|index| PATTERNS[index].1)
}

/// Commands that only show something or make a folder.
const LOOKS: &[&str] = &[
    "cd",
    "pwd",
    "ls",
    "dir",
    "echo",
    "type",
    "cat",
    "head",
    "tail",
    "more",
    "findstr",
    "grep",
    "rg",
    "where",
    "which",
    "tree",
    "wc",
    "sort",
    "mkdir",
    "md",
    "ver",
    "whoami",
    "hostname",
    "date",
    "tasklist",
    "systeminfo",
    "get-content",
    "gc",
    "get-childitem",
    "gci",
    "select-string",
    "get-location",
    "set-location",
    "test-path",
    "get-process",
    "get-date",
    "write-output",
    "measure-object",
    "select-object",
    "sort-object",
    "format-table",
    "format-list",
    "out-string",
];

/// The parts of git that neither run a program nor reach another computer.
const GIT_LOOKS: &[&str] = &[
    "status",
    "log",
    "show",
    "branch",
    "rev-parse",
    "ls-files",
    "blame",
];

/// Whether `command` only looks at things on this computer. Any other command
/// is a program, or starts one, and a script says nothing about what it sends.
#[must_use]
pub fn only_looks(command: &str) -> bool {
    // A part that is worked out first, or another computer's folder.
    if command.contains(['(', '{', '`', '$', '%', '^', '<', '@'])
        || command.contains("\\\\")
        || command.contains("//")
    {
        return false;
    }
    let mut parts = (command.split(['\n', ';', '|', '&']).map(str::trim)).filter(|p| !p.is_empty());
    parts.all(|part| {
        let mut words = part.split_whitespace().map(str::to_lowercase);
        let first = words.next().unwrap_or_default();
        LOOKS.contains(&first.as_str())
            || first == "git"
                && words
                    .next()
                    .is_some_and(|w| GIT_LOOKS.contains(&w.as_str()))
    })
}

/// The addresses in a command, as the shell passes them on.
pub fn addresses(command: &str) -> impl Iterator<Item = &str> {
    command
        .split(|c: char| c.is_whitespace() || "\"'`<>|".contains(c))
        .filter(|word| word.contains("://"))
}

#[cfg(test)]
#[path = "tests/guard_outside.rs"]
mod tests;
