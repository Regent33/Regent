//! Commands that are nobody's business to stop on an ordinary day, and are
//! once Regent has read something from outside: a page may be what wants them.
//! They delete, or they send something out. `guard` asks about the rest.

use regex::RegexSet;
use std::sync::OnceLock;

const PATTERNS: &[(&str, &str)] = &[
    (
        r"(?i)\b(copy|cp|copy-item)\s+(/\w\s+)*(nul|/dev/null)\s+[^\s>|&;]",
        "empties a file",
    ),
    (
        r"(?im)(^|[;&|({\n]|\b(then|do|xargs|sudo|cmd(\.exe)?\s+/[ck])\s)\s*(rm|del|erase|rmdir|rd|ri|unlink|shred|remove-item|clear-content|clc|truncate|clear-recyclebin)\b",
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
        r"(?i)\bgh\s+(gist|release|secret|issue|pr)\s+(create|upload|set|comment|edit)\b|\bgh\s+api\b[^\n]*\s(-f|--field|--raw-field|--input|-X)\b|\bgit\s+(push|remote\s+(add|set-url))\b",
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

/// The files a command deletes by name; `guard` asks about patterns and folders.
pub fn deleted(command: &str) -> impl Iterator<Item = &str> {
    fn names(part: &str) -> Option<&str> {
        let (word, names) = part.trim_start().split_once(char::is_whitespace)?;
        let deletes = ["del", "erase", "rm", "unlink", "remove-item", "ri"];
        (deletes.iter().any(|w| word.eq_ignore_ascii_case(w))).then_some(names)
    }
    let parts = command.split(['\n', ';', '|', '&']);
    // `/q` is a switch, `/home/me/a.txt` is not.
    let switch = |w: &&str| w.starts_with('-') || w.starts_with('/') && w.len() < 4;
    let named = parts.filter_map(names).flat_map(words);
    named.filter(move |word| !switch(word))
}

/// Words as a shell takes them: one in quotes keeps its spaces.
fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        rest = rest.trim_start();
        let first = rest.chars().next()?;
        let quoted = matches!(first, '"' | '\'');
        let from = &rest[usize::from(quoted)..];
        let end = from.find(|c: char| {
            if quoted {
                c == first
            } else {
                c.is_whitespace()
            }
        });
        let end = end.unwrap_or(from.len());
        rest = from[end..]
            .strip_prefix(first)
            .filter(|_| quoted)
            .unwrap_or(&from[end..]);
        Some(&from[..end])
    })
}

/// The files a command writes over with `>`: not `>>`, not `2>&1`, not nothing.
pub fn written_over(command: &str) -> impl Iterator<Item = &str> {
    let ends = |c: char| c.is_whitespace() || "<>|;&()".contains(c);
    command.match_indices('>').filter_map(move |(at, _)| {
        let after = &command[at + 1..];
        if command[..at].ends_with('>') || after.starts_with(['>', '&', '=']) {
            return None;
        }
        // `>|` writes over it even where the shell was told not to.
        let after = after.trim_start_matches('|').trim_start();
        let name = match after.chars().next()? {
            quote @ ('"' | '\'') => after[1..].split(quote).next()?,
            _ => after.split(ends).next()?,
        };
        let nowhere = ["nul", "$null", "/dev/null", "con"].iter();
        let nothing = name.is_empty() || nowhere.clone().any(|n| name.eq_ignore_ascii_case(n));
        (!nothing).then_some(name)
    })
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
    if command.contains(['(', '{', '`', '$', '%', '^', '<', '@']) || leaves_this_computer(command) {
        return false;
    }
    let mut parts = (command.split(['\n', ';', '|', '&']).map(str::trim)).filter(|p| !p.is_empty());
    parts.all(|part| {
        let words: Vec<String> = part.split_whitespace().map(str::to_lowercase).collect();
        let Some((first, rest)) = words.split_first() else {
            return true;
        };
        let looks = match (first.as_str(), rest) {
            ("git", [second, rest @ ..]) => {
                // `git branch -D x` and `git branch x` change something.
                let lists = |w: &String| {
                    w.starts_with("--") && !w.contains("del") && !w.contains("force")
                        || ["-a", "-r", "-v", "-vv", "-l"].contains(&w.as_str())
                };
                GIT_LOOKS.contains(&second.as_str())
                    && (second.as_str() != "branch" || rest.iter().all(lists))
            }
            (first, _) => LOOKS.contains(&first),
        };
        looks && !rest.iter().any(|word| starts_or_writes(first, word))
    })
}

/// `\\there`, `//there`, `\/there` and `\??\UNC\there` are one to Windows.
fn leaves_this_computer(command: &str) -> bool {
    // Quotes in the middle are nothing to a shell: `\""\there`.
    let command = command.replace(['"', '\''], "").replace('/', r"\");
    command.contains(r"\\") || command.contains(r"\??\")
}

/// A flag that makes a command that looks start a program or write a file:
/// `rg --pre send.cmd`, `sort -o notes.txt`.
fn starts_or_writes(command: &str, word: &str) -> bool {
    let long = [
        "--pre",
        "--hostname-bin",
        "--compress-prog",
        "--output",
        "--ext-diff",
        "--textconv",
        "--show-signature",
        "--upload",
    ];
    let short = word.starts_with('-') && !word.starts_with("--") && word.contains('o');
    long.iter().any(|flag| word.starts_with(flag)) && !word.starts_with("--pretty")
        || ["sort", "tree"].contains(&command) && (short || word.starts_with("/o"))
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
