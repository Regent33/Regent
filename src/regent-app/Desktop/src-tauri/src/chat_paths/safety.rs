//! Which existing paths a chat link may open. Never a program: executables
//! and scripts (by extension, PATHEXT or a Unix executable bit), and never
//! Regent's own sealed files. Split from `chat_paths.rs` (file-size rule).

use std::path::{Path, PathBuf};

/// Extensions Windows (or a script host) would run rather than show. PATHEXT
/// adds whatever else this machine executes.
#[rustfmt::skip]
const RUNS: &[&str] = &[
    "exe", "msi", "msp", "mst", "bat", "cmd", "com", "scr", "pif", "cpl", "ps1", "psm1", "psd1",
    "ps1xml", "psc1", "vbs", "vbe", "vb", "js", "jse", "wsf", "wsh", "ws", "wsc", "hta", "lnk",
    "url", "website", "reg", "jar", "appref-ms", "application", "gadget", "msc", "scf", "inf",
    "ins", "isp", "sct", "shb", "shs", "chm", "hlp", "xbap", "xll", "library-ms",
    "settingcontent-ms", "search-ms", "searchconnector-ms", "diagcab", "theme", "themepack",
    "rdp", "ica", "appx", "appxbundle", "msix", "msixbundle", "iso", "img", "vhd", "vhdx", "py",
    "pyw", "pyz", "pl", "rb", "sh", "bash", "zsh", "fish", "command", "tool", "app", "pkg",
    "dmg", "deb", "rpm", "appimage", "run", "desktop", "docm", "dotm", "xlsm", "xltm", "xlam",
    "pptm", "potm", "ppam", "sldm",
    // Python's compiled files, Java's starter, Office's old and add-in files
    // (all can hold a program), and its data links (blind audit 2026-12-28).
    "pyc", "pyo", "pyzw", "jnlp", "doc", "dot", "xls", "xlt", "xla", "xlsb", "xlw", "ppt", "pot",
    "pps", "ppa", "vsto", "slk", "iqy", "oqy", "rqy", "dqy", "udl", "odc", "accdb", "accde",
    "accda", "mdb", "mde", "ade", "adp", "wim",
];

/// The parts of a Regent home tools may use; everything else there is sealed.
const OPEN: &[&str] = &["artifacts", "attachments", "logs"];

/// Would opening this run it?
pub(crate) fn runs(path: &Path, meta: &std::fs::Metadata) -> bool {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !ext.is_empty() && (RUNS.contains(&ext.as_str()) || pathext_has(&ext)) {
        return true;
    }
    executable_bit(meta)
}

fn pathext_has(ext: &str) -> bool {
    std::env::var("PATHEXT").is_ok_and(|list| listed(&list, ext))
}

/// Whether a PATHEXT-style list (`.COM;.EXE;.BAT`) names `ext`.
pub(crate) fn listed(list: &str, ext: &str) -> bool {
    list.split(';')
        .any(|e| e.trim().trim_start_matches('.').eq_ignore_ascii_case(ext))
}

#[cfg(unix)]
fn executable_bit(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable_bit(_meta: &std::fs::Metadata) -> bool {
    false
}

/// Inside a Regent home (`$REGENT_HOME`, any `.regent` folder, any profile
/// under `.regent-profiles`) but outside its artifacts, attachments and logs.
/// Same split as the tools' seal (regent-tools `paths.rs`).
pub(crate) fn sealed(path: &Path) -> bool {
    let env_home = std::env::var_os("REGENT_HOME").map(PathBuf::from);
    let named = |p: &Path, name: &str| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
    };
    let mut homes: Vec<&Path> = path
        .ancestors()
        .skip(1)
        .filter(|a| {
            named(a, ".regent")
                || a.parent().is_some_and(|p| named(p, ".regent-profiles"))
                || env_home.as_deref().is_some_and(|h| same(a, h))
        })
        .collect();
    homes.reverse(); // outermost first: `.regent/artifacts/x/.regent` stays open
    homes.first().is_some_and(|home| {
        let first = path
            .strip_prefix(home)
            .ok()
            .and_then(|rest| rest.components().next());
        !first.is_some_and(|c| OPEN.iter().any(|o| c.as_os_str().eq_ignore_ascii_case(o)))
    })
}

fn same(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    a == b || canon(a) == canon(b)
}
