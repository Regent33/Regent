//! The keys in a repo's own config that make git start a program (sandbox
//! critic C1, r2 CR3), in one place: a sandboxed command could have written
//! any of them, so [`super::run`] refuses a repo that sets one.

/// `<section>.<key>` and `<section>.<name>.<key>` settings whose value git
/// runs as a program, or that move the work tree out of the workspace
/// (`git help config`, 2.53). Lowercase.
const PROGRAMS: &[(&str, &str)] = &[
    ("core", "fsmonitor"),
    ("core", "hookspath"),
    ("core", "sshcommand"),
    ("core", "gitproxy"),
    ("core", "askpass"),
    ("core", "editor"),
    ("core", "pager"),
    ("core", "worktree"),
    ("core", "alternaterefscommand"),
    ("sequence", "editor"),
    ("diff", "external"),
    ("diff", "textconv"),
    ("diff", "command"),
    ("merge", "driver"),
    ("remote", "uploadpack"),
    ("remote", "receivepack"),
    ("remote", "vcs"),
    ("uploadpack", "packobjectshook"),
    ("gc", "recentobjectshook"),
    ("interactive", "difffilter"),
    ("trailer", "cmd"),
    ("trailer", "command"),
    ("sendemail", "tocmd"),
    ("sendemail", "cccmd"),
    ("sendemail", "headercmd"),
    ("sendemail", "sendmailcmd"),
];
/// Whole sections: every key in them can start a program or redirect git.
const SECTIONS: &[&str] = &[
    "filter",
    "gpg",
    "credential",
    "include",
    "includeif",
    "url",
    "protocol",
    "difftool",
    "mergetool",
    "pager",
    "browser",
    "man",
    "guitool",
    "instaweb",
    // Newer git runs hooks from here, wherever `core.hooksPath` points.
    "hook",
];
/// What a repo may say to git-lfs, which git starts as a filter: nearly the
/// names git-lfs itself takes from a repo's `.lfsconfig`. Its other settings
/// can start programs (`lfs.extension.<x>.clean`, `lfs.customtransfer.<x>.path`).
const LFS: &[&str] = &[
    "repositoryformatversion",
    "access",
    "locksverify",
    "url",
    "pushurl",
    "fetchinclude",
    "fetchexclude",
    "allowincompletepush",
    "skipdownloaderrors",
    "gitprotocol",
    "concurrenttransfers",
];
/// Flagged when git would reach the remote through `ext::`, which is a command.
/// A folder starts nothing here: only a push would run its hooks, and
/// [`pushable`] refuses that.
const URLS: &[(&str, &str)] = &[("remote", "url"), ("remote", "pushurl")];

/// Whether lowercase `key` is `section.leaf` or `section.<name>.leaf`.
fn is(key: &str, (section, leaf): (&str, &str)) -> bool {
    let rest = key.strip_prefix(section).and_then(|r| r.strip_prefix('.'));
    rest.is_some_and(|r| r == leaf || r.ends_with(&format!(".{leaf}")))
}

/// Whether a repo-local key would make git start a program.
pub(crate) fn runs_a_program(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    let lfs = key.strip_prefix("lfs.");
    lfs.is_some_and(|rest| !LFS.contains(&rest.rsplit('.').next().unwrap_or(rest)))
        || PROGRAMS.iter().any(|&p| is(&key, p))
        || SECTIONS
            .iter()
            .any(|s| key.strip_prefix(s).is_some_and(|r| r.starts_with('.')))
}

/// Whether git reaches `url` as a folder on this machine (a path or
/// `file://`): pushing there runs that repo's own hooks.
fn local(url: &str) -> bool {
    if url.to_ascii_lowercase().starts_with("file://") {
        return true;
    }
    if url.contains("://") {
        return false;
    }
    // git's own rule: scp-like `host:path` has its ':' before any '/', and
    // a one-letter host is a drive (`C:\repo`).
    url.split_once(':')
        .is_none_or(|(host, _)| host.len() == 1 || host.contains(['/', '\\']))
}

/// Whether Regent's own push may go to `url`: https, or ssh (`ssh://` or
/// scp-like `[user@]host:path`). A folder or `file://` (its hooks run),
/// `ext::` or another helper (a program) and plain http are refused.
pub(crate) fn pushable(url: &str) -> bool {
    match url.to_ascii_lowercase().split_once("://") {
        Some((scheme, _)) => matches!(scheme, "https" | "ssh" | "git+ssh" | "ssh+git"),
        None => !local(url) && !url.contains("::"),
    }
}

/// Every setting in the same output that isn't the repo's own. What an include
/// brought in stands there already.
pub(crate) fn owners(listing: &str) -> Vec<(String, String)> {
    let parts: Vec<&str> = listing.split('\0').collect();
    let entries = parts.as_chunks::<2>().0.iter().filter(|entry| {
        !matches!(entry[0], "local" | "worktree") && !entry[1].starts_with("include")
    });
    entries
        .map(|entry| {
            // A key alone on its line means "true".
            let (key, value) = entry[1].split_once('\n').unwrap_or((entry[1], "true"));
            (key.to_owned(), value.to_owned())
        })
        .collect()
}

/// The repo-local keys from `git config --list --show-scope -z` output that
/// start a program. Entries are `scope NUL key LF value NUL`.
pub(crate) fn planted(listing: &str) -> Vec<String> {
    let mut parts = listing.split('\0');
    let mut found = Vec::new();
    while let (Some(scope), Some(entry)) = (parts.next(), parts.next()) {
        let (key, value) = entry.split_once('\n').unwrap_or((entry, ""));
        let url = URLS.iter().any(|&u| is(&key.to_ascii_lowercase(), u));
        let hostile = value.to_ascii_lowercase().starts_with("ext::");
        if matches!(scope, "local" | "worktree")
            && (runs_a_program(key) || (url && hostile))
            && !found.contains(&key.to_string())
        {
            found.push(key.to_string());
        }
    }
    found
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
