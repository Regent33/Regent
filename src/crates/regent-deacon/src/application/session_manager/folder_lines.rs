//! What a session is told about folders: the one it works in, and the one its
//! own files go to. Split from `prompt_lines.rs` (file-size rule).

/// Which folder a session works in. Nobody told him: most work began with a
/// search for a file the user had named, and a new one went to the wrong place
/// (benchmark, 2026-12-28). Another folder can be opened later, so it says that too.
pub(in super::super) fn folder_line(folder: &std::path::Path) -> String {
    let git = match folder.ancestors().any(|dir| dir.join(".git").exists()) {
        true => "part of a git project",
        false => "not in a git project",
    };
    let folder = folder.display().to_string();
    format!(
        "\n\nThis session works in the folder {} ({git}), unless the user opened another one \
         since. A path without a folder starts there: read a file the user names straight away, \
         without looking for it first, and put a new one there when they name no other place.",
        folder.strip_prefix(r"\\?\").unwrap_or(&folder)
    )
}

/// Where a session's files go: `$REGENT_HOME/artifacts`, or for a platform
/// session (external ingress) its own `artifacts/chat`, so a stranger never
/// writes where the owner's work lives (critic I1); a guest gets a folder of
/// their own in there. The ONE place it is chosen: the prompt line and the
/// tool context both read it.
pub(in super::super) fn artifacts_area(key: Option<&str>) -> std::path::PathBuf {
    let home = crate::application::http_serve::regent_home();
    match key {
        Some(key) if regent_gateway::is_guest(key) => regent_gateway::guest_area(&home, key),
        Some(_) => home.join("artifacts").join(regent_tools::CHAT_ARTIFACTS),
        None => home.join("artifacts"),
    }
}

/// Directive pointing the agent at the per-object artifacts area under the
/// real `$REGENT_HOME` (env, else `~/.regent` — never a cwd-relative guess:
/// an unset env used to silence this line and the agent then invented a
/// `.regent/` folder inside whatever directory the deacon ran from).
pub(in super::super) fn artifacts_line(key: Option<&str>) -> String {
    let dir = artifacts_area(key);
    // `sales.csv` and "write report.json": the report went where nobody
    // looked for it (benchmark, 2026-12-28).
    let beside = match key {
        None => {
            " What you made for them before lies there too: when they speak of a past project, look there \
             before you ask where it is. One exception: a file that is made from the user's files, or that they give a name, goes \
             into the folder this session works in, or beside those files when they lie elsewhere."
        }
        Some(_) => "",
    };
    format!(
        "\n\nWhen you generate a new standalone artifact or file to send (screenshots included — \
         not edits to the user's existing files), create a dedicated folder for it under {} — one \
         subfolder per object, e.g. {}{}<short-slug>/ — put its files there, and tell the user the \
         path. Never create files elsewhere for these; use the user's working directory only for \
         changes to their existing project.{beside}",
        dir.display(),
        dir.display(),
        std::path::MAIN_SEPARATOR,
    )
}
