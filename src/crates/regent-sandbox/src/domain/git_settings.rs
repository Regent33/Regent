//! Git's settings, read strictly: which of them can start a program. Only what
//! is known to be harmless is, and a line that isn't understood is none of it.

/// Names and switches. `*` stands for a name of the repository's own.
const PLAIN: &[&str] = &[
    "core.repositoryformatversion",
    "core.filemode",
    "core.logallrefupdates",
    "core.symlinks",
    "core.ignorecase",
    "core.precomposeunicode",
    "core.autocrlf",
    "core.eol",
    "core.safecrlf",
    "core.longpaths",
    "core.quotepath",
    "user.name",
    "user.email",
    "init.defaultbranch",
    "branch.*.merge",
    "branch.*.rebase",
    "remote.*.fetch",
    "remote.*.tagopt",
    "remote.*.prune",
    "fetch.prune",
    "pull.rebase",
    "pull.ff",
    "push.default",
    "push.autosetupremote",
    "push.followtags",
    "merge.ff",
    "merge.conflictstyle",
    "rebase.autosquash",
    "rerere.enabled",
    "color.ui",
    "extensions.objectformat",
    "extensions.refstorage",
];
/// Only switched off: on, they start something or make `.git` another thing.
const OFF: &[&str] = &["core.bare", "commit.gpgsign", "core.fsmonitor"];
/// Where to fetch from. `ext::` there is a program.
const ADDRESS: &[&str] = &["remote.*.url", "remote.*.pushurl", "branch.*.remote"];

/// Whether `new` has nothing that could start a program but what `old` had
/// already, and still has all of that. `Err` names the setting.
pub(crate) fn harmless(new: &str, old: &str) -> Result<(), String> {
    let (new, old) = (settings(new)?, settings(old).unwrap_or_default());
    let other = |all: &[(String, String)]| -> Vec<(String, String)> {
        all.iter()
            .filter(|set| !is_harmless(set))
            .cloned()
            .collect()
    };
    let (new, old) = (other(&new), other(&old));
    match new.iter().find(|set| !old.contains(set)) {
        Some((name, _)) => Err(format!("the setting `{name}`")),
        None if new != old => Err("a setting of the owner's is gone".to_owned()),
        None => Ok(()),
    }
}

/// `text` with only what is harmless in it, and the names of what was left out.
/// A line that isn't understood is left out too.
pub(crate) fn only_harmless(text: &str) -> (String, Vec<String>) {
    let (mut kept, mut gone, mut head) = (String::new(), Vec::new(), "");
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            head = line;
            continue;
        }
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        let alone = format!("{head}\n\t{line}\n");
        match harmless(&alone, "") {
            Ok(()) => kept += &alone,
            Err(why) => gone.push(why),
        }
    }
    (kept, gone)
}

fn is_harmless((name, value): &(String, String)) -> bool {
    let general = match (name.split_once('.'), name.rsplit_once('.')) {
        (Some((section, rest)), Some((_, key))) if rest != key => format!("{section}.*.{key}"),
        _ => name.clone(),
    };
    let among = |list: &[&str]| list.contains(&general.as_str());
    let off = || matches!(value.as_str(), "false" | "no" | "off" | "0");
    among(PLAIN) || (among(OFF) && off()) || (among(ADDRESS) && is_address(value))
}

/// The name of a remote, or an address on the web or behind `ssh`. A folder on
/// this computer isn't: its own hooks run there.
fn is_address(value: &str) -> bool {
    let plain = |text: &str| {
        let fine = |c: char| c.is_ascii_alphanumeric() || "._-~/@%+".contains(c);
        !text.is_empty() && !text.starts_with('-') && text.chars().all(fine)
    };
    let at_host = |rest: &str| {
        let host = rest.split('/').next().unwrap_or_default();
        let port = |port: &str| port.chars().all(|c| c.is_ascii_digit());
        let (host, number) = host.split_once(':').unwrap_or((host, ""));
        plain(host) && port(number) && !host.contains("@-") && rest.chars().all(plain_or)
    };
    for way in ["https://", "http://", "ssh://"] {
        if let Some(rest) = value.strip_prefix(way) {
            return at_host(rest);
        }
    }
    match value.split_once(':') {
        // `git@github.com:owner/project.git`
        Some((host, path)) => {
            host.contains('@')
                && plain(host)
                && !host.contains(['/', '%'])
                && plain(path)
                && !host.contains("@-")
        }
        None => plain(value) && !value.contains(['/', '@', '%']) && value != "." && value != "..",
    }
}

fn plain_or(c: char) -> bool {
    c.is_ascii_alphanumeric() || "._-~/@%+:".contains(c)
}

/// Each setting with its value, sections and keys in small letters.
fn settings(text: &str) -> Result<Vec<(String, String)>, String> {
    let (mut all, mut section) = (Vec::new(), None::<String>);
    for line in text.lines() {
        let line = line.trim();
        let strange = || format!("the line `{}`", line.chars().take(80).collect::<String>());
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        // At its end it goes on in the next line.
        if line.ends_with('\\') || line.chars().any(|c| c.is_control() && c != '\t') {
            return Err(strange());
        }
        let word = |text: &str| {
            !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        };
        if let Some(head) = line.strip_prefix('[') {
            let head = head.strip_suffix(']').ok_or_else(strange)?;
            section = Some(match head.split_once(' ') {
                Some((name, own)) => {
                    let own = own
                        .trim()
                        .strip_prefix('"')
                        .and_then(|own| own.strip_suffix('"'));
                    let own = own.filter(|own| !own.contains(['"', '\\']));
                    let own = own.filter(|_| word(name)).ok_or_else(strange)?;
                    format!("{}.{own}", name.to_lowercase())
                }
                None if word(head) => head.to_lowercase(),
                None => return Err(strange()),
            });
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or((line, "true"));
        let (key, section) = (key.trim(), section.as_ref().ok_or_else(strange)?);
        if !word(key) {
            return Err(strange());
        }
        let value = value.trim().to_owned();
        all.push((format!("{section}.{}", key.to_lowercase()), value));
    }
    Ok(all)
}

#[cfg(test)]
#[path = "tests/git_settings.rs"]
mod tests;
