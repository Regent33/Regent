//! What a command may leave in a project's `.git`. All of it was put back once,
//! so an empty project could never get a repository, and `git remote add` was
//! undone with "ok" on its lips (tester, 2027-01-02). What stays can't start a
//! program when the owner next runs git.

use crate::domain::defaults::git_data;
use crate::domain::git_settings::{harmless, only_harmless};
use std::fs;
use std::path::{Path, PathBuf};

/// So many names are looked at. One with more can't be told harmless.
const MOST: usize = 200_000;

/// Whether `git`, made by a command where there was none, starts nothing: git's
/// data, hooks that are only samples, and settings that name no program. `Err`
/// says what else is there.
pub(super) fn harmless_repository(git: &Path) -> Result<(), String> {
    let real = |path: &Path| fs::symlink_metadata(path).is_ok_and(|m| m.is_dir());
    if !real(git) {
        return Err("it isn't a folder".to_owned());
    }
    for name in names(git)? {
        let at = git.join(&name);
        let fine = match name.as_str() {
            "hooks" => real(&at) && names(&at)?.iter().all(|hook| hook.ends_with(".sample")),
            "info" => real(&at) && names(&at)?.iter().all(|file| file == "exclude"),
            "branches" => real(&at) && names(&at)?.is_empty(),
            "description" => true,
            "config" => {
                let text = fs::read_to_string(&at).map_err(|e| e.to_string())?;
                harmless(&text, "")?;
                true
            }
            _ => git_data(Path::new(&name)),
        };
        if !fine {
            return Err(format!("`{name}`"));
        }
    }
    match links(git) {
        Some(links) if links.is_empty() => Ok(()),
        _ => Err("a link that leads out of it".to_owned()),
    }
}

/// Takes out of `git`, made by a command, what could start a program, and leaves
/// the rest: a new project keeps its repository also when a tool has set hooks
/// in it. What goes is kept in `aside`. Returns what that was; `Err`, and the
/// whole `git` has to go.
pub(super) fn tame(git: &Path, aside: &Path) -> Result<Vec<String>, String> {
    let mut gone = Vec::new();
    let mut take = |at: &Path, name: String| {
        let kept = aside.join(name.replace('/', "-"));
        let moved = fs::create_dir_all(aside).and_then(|()| fs::rename(at, kept));
        moved.map(|()| gone.push(format!("`{name}`")))
    };
    let real = fs::symlink_metadata(git).is_ok_and(|m| m.is_dir());
    for name in names(git).ok().filter(|_| real).into_iter().flatten() {
        let (at, err) = (git.join(&name), |e: std::io::Error| e.to_string());
        let folder = fs::symlink_metadata(&at).is_ok_and(|m| m.is_dir());
        match name.as_str() {
            "hooks" | "info" if folder => {
                let fine = |file: &String| file.ends_with(".sample") || file == "exclude";
                for file in names(&at)?.into_iter().filter(|file| !fine(file)) {
                    take(&at.join(&file), format!("{name}/{file}")).map_err(err)?;
                }
            }
            "description" | "branches" | "config" => {}
            _ if git_data(Path::new(&name)) => {}
            _ => take(&at, name).map_err(err)?,
        }
    }
    let config = git.join("config");
    let text = fs::read_to_string(&config).map_err(|e| e.to_string())?;
    let (kept, left_out) = only_harmless(&text);
    if !left_out.is_empty() {
        take(&config, "config".to_owned()).map_err(|e| e.to_string())?;
        fs::write(&config, kept).map_err(|e| e.to_string())?;
        gone.extend(left_out);
    }
    harmless_repository(git).map(|()| gone)
}

fn names(dir: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    entries
        .map(|entry| match entry {
            Ok(entry) => Ok(entry.file_name().to_string_lossy().into_owned()),
            Err(e) => Err(e.to_string()),
        })
        .collect()
}

/// The links in `git` that the owner's own git would write through: the message
/// of their next commit into `.git/COMMIT_EDITMSG`, a line of their next
/// checkout into `.git/logs/HEAD`, wherever those lead. `objects` is left out:
/// git makes every file there anew. `None`: too much to look at.
pub(super) fn links(git: &Path) -> Option<Vec<PathBuf>> {
    let (mut found, mut todo, mut seen) = (Vec::new(), vec![git.to_path_buf()], 0);
    while let Some(dir) = todo.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            seen += 1;
            if seen > MOST {
                return None;
            }
            let (at, kind) = (entry.path(), entry.file_type());
            // A junction says that it is a folder, and is a link all the same.
            if kind.is_ok_and(|kind| kind.is_symlink()) || fs::read_link(&at).is_ok() {
                found.push(at);
            } else if at.is_dir() && !holds_objects(git, &at) {
                todo.push(at);
            }
        }
    }
    Some(found)
}

/// The repository's own store, or a submodule's. Not a branch of that name.
fn holds_objects(git: &Path, dir: &Path) -> bool {
    let inside = dir.strip_prefix(git).unwrap_or(dir);
    let among = |name: &str| inside.iter().any(|part| part.eq_ignore_ascii_case(name));
    inside.ends_with("objects") && !among("refs") && !among("logs")
}

/// Takes those links away that weren't there `before`. What they led to stays.
/// Returns a notice for the model, empty when there were none.
pub(super) fn without_links(git: &Path, before: &[PathBuf]) -> String {
    let Some(links) = links(git) else {
        return "\n[regent sandbox] `.git` holds too much to check it for links. Don't run git \
                outside the sandbox until the owner has looked at it.\n"
            .to_owned();
    };
    let mut gone = Vec::new();
    for link in links {
        let removed = || fs::remove_file(&link).or_else(|_| fs::remove_dir(&link));
        if !before.contains(&link) {
            match removed() {
                Ok(()) => gone.push(link.display().to_string()),
                Err(e) => gone.push(format!("{} (still there: {e})", link.display())),
            }
        }
    }
    if gone.is_empty() {
        return String::new();
    }
    tracing::warn!(paths = ?gone, "sandbox: links taken out of .git");
    format!(
        "\n[regent sandbox] links in `.git` would have the owner's git write somewhere else; they \
         were removed: {}.\n",
        gone.join(", ")
    )
}

#[cfg(test)]
#[path = "tests/own_git.rs"]
mod tests;
