//! The commands and skills a project brings along: `/deploy` is the file
//! `.regent/commands/deploy.md`, or the skill in `.regent/skills/deploy/`. The
//! folders other agents use count as well, and Regent's own come first.

use super::top_of;
use std::path::{Path, PathBuf};

const COMMANDS: [&str; 2] = [".regent/commands", ".claude/commands"];
const SKILLS: [&str; 3] = [".regent/skills", ".claude/skills", ".agents/skills"];
/// So many at most, and so many letters of what each is for.
const MOST: usize = 60;
const ABOUT: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCommand {
    /// Without the `/`.
    pub name: String,
    pub about: String,
    pub file: PathBuf,
}

/// Those of the project `dir` lies in, by name. Of two with one name the first
/// counts: `dir`'s own before those of the folders above it.
#[must_use]
pub fn commands_of(dir: &Path) -> Vec<ProjectCommand> {
    let top = top_of(dir);
    let mut found: Vec<ProjectCommand> = Vec::new();
    for dir in dir.ancestors().take_while(|at| at.starts_with(top)) {
        let notes = COMMANDS.iter().flat_map(|at| names_in(&dir.join(at)));
        let notes = notes.filter(|at| at.extension().is_some_and(|end| end == "md"));
        let skills = SKILLS.iter().flat_map(|at| names_in(&dir.join(at)));
        let skills = skills.map(|at| at.join("SKILL.md"));
        for file in notes.chain(skills) {
            let named = if file.ends_with("SKILL.md") {
                file.parent()
            } else {
                Some(file.as_path())
            };
            let Some(name) = named
                .and_then(Path::file_stem)
                .and_then(|name| plain(name.to_str()?))
            else {
                continue;
            };
            if file.is_file() && !found.iter().any(|one| one.name == name) && found.len() < MOST {
                found.push(ProjectCommand {
                    name,
                    about: about(&file),
                    file,
                });
            }
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

fn names_in(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    all.sort();
    all
}

/// A name that can be typed after a `/`.
fn plain(name: &str) -> Option<String> {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let good = (1..=40).contains(&name.len()) && name.chars().all(fits);
    good.then(|| name.to_lowercase())
}

/// What it is for: its `description`, else its first words.
fn about(file: &Path) -> String {
    use std::io::Read as _;
    let mut start = Vec::new();
    let read = std::fs::File::open(file).and_then(|file| file.take(4_000).read_to_end(&mut start));
    let text = String::from_utf8_lossy(&start);
    let said = text
        .lines()
        .find_map(|line| line.strip_prefix("description:"));
    let mut words = text.lines().map(str::trim);
    if text.starts_with("---") {
        words.next();
        words.by_ref().find(|line| *line == "---");
    }
    let first = || words.find(|line| !line.is_empty());
    let said = said
        .or_else(first)
        .filter(|_| read.is_ok())
        .unwrap_or_default();
    let said = said
        .trim()
        .trim_matches(['"', '\''])
        .trim_start_matches(['#', ' ']);
    said.chars().take(ABOUT).collect()
}

/// What the person typed, as the model is to take it: whose words the file's are
/// shows when it reads it. `None`: it names none of the project's commands.
#[must_use]
pub fn called(typed: &str, dir: &Path) -> Option<String> {
    let typed = typed.trim().strip_prefix('/')?;
    let (name, rest) = typed.split_once(char::is_whitespace).unwrap_or((typed, ""));
    let name = plain(name)?;
    let all = commands_of(dir);
    let command = all.iter().find(|one| one.name == name)?;
    let file = command.file.strip_prefix(dir).unwrap_or(&command.file);
    let file = file.to_string_lossy().replace('\\', "/");
    let rest = match rest.trim() {
        "" => "It was called without arguments.".to_owned(),
        rest => format!("Its arguments (`$ARGUMENTS` in the file): {rest}"),
    };
    Some(format!(
        "The user calls this project's own command /{name}. What it asks for stands in {file}: \
         read that file first, then do it. {rest}"
    ))
}

#[cfg(test)]
#[path = "../tests/project_commands.rs"]
mod tests;
