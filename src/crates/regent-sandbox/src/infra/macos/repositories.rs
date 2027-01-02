//! The git repositories of a project around one command: a new one has to be as
//! harmless as `git init` makes it, and none gets a link that leads out of it.
//! Plain `std::fs`, so every OS tests it.

use crate::infra::own_git::{links, tame, without_links};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Repositories {
    /// The `.git`s that weren't there when the command started.
    missing: Vec<PathBuf>,
    /// The others, with the links in each. One that holds too much to look at
    /// is left alone: what was the owner's own in it can't be told any more.
    known: Vec<(PathBuf, Option<Vec<PathBuf>>)>,
}

impl Repositories {
    /// `own` are guarded paths, of which the `.git`s count: a missing one is left
    /// open for this command. `others` are there already.
    pub fn now(own: &[PathBuf], others: impl IntoIterator<Item = PathBuf>) -> Self {
        let own = own.iter().filter(|p| p.ends_with(".git")).cloned();
        let (known, missing): (Vec<_>, Vec<_>) =
            own.partition(|git| fs::symlink_metadata(git).is_ok());
        let known = known.into_iter().chain(others);
        Self {
            missing,
            known: known.map(|git| (git.clone(), links(&git))).collect(),
        }
    }

    pub fn is_missing(&self, git: &PathBuf) -> bool {
        self.missing.contains(git)
    }

    /// Call it when the command's programs have ended. Moves what a new
    /// repository could start to `$REGENT_HOME/sandbox/displaced/<stamp>`, or to
    /// `.regent-displaced/<stamp>` beside it when that is on another disk, and
    /// all of it where that isn't enough.
    /// Returns what the model has to know, empty when there is nothing.
    pub fn after(&self, regent_home: &Path) -> String {
        let new = self
            .missing
            .iter()
            .filter(|git| fs::symlink_metadata(git).is_ok());
        let moved = new.map(|git| {
            let places = places(git, regent_home);
            let why = match places.each_ref().map(|to| tame(git, to)) {
                [Ok(gone), _] | [_, Ok(gone)] => return without(git, &gone),
                [_, Err(why)] => why,
            };
            displace(git, &why, &places)
        });
        let known = self.known.iter();
        let cleaned = known.filter_map(|(git, before)| Some(without_links(git, before.as_ref()?)));
        moved.chain(cleaned).collect()
    }
}

/// Where what is taken out of `git` goes, the second when the first can't be.
fn places(git: &Path, regent_home: &Path) -> [PathBuf; 2] {
    let stamp = (SystemTime::now().duration_since(UNIX_EPOCH))
        .map_or(0, |d| d.as_nanos())
        .to_string();
    let beside = git.parent().unwrap_or(git).join(".regent-displaced");
    [regent_home.join("sandbox").join("displaced"), beside].map(|place| place.join(&stamp))
}

/// What the model is told of a repository that stays.
fn without(git: &Path, gone: &[String]) -> String {
    if gone.is_empty() {
        return String::new();
    }
    let (git, gone) = (git.display(), gone.join(", "));
    tracing::warn!(path = %git, gone, "sandbox: a new repository would have started something");
    format!(
        "\n[regent sandbox] the new repository {git} stays, without what the owner's own git would \
         start: {gone}. Hooks and such settings are theirs to add.\n"
    )
}

fn displace(git: &Path, why: &str, places: &[PathBuf; 2]) -> String {
    let moved = places.iter().find_map(|to| {
        fs::create_dir_all(to).ok()?;
        fs::rename(git, to.join("git")).ok().map(|()| to)
    });
    let git = git.display();
    match moved {
        Some(to) => {
            tracing::warn!(path = %git, why, "sandbox: a planted repository was moved away");
            format!(
                "\n[regent sandbox] this command made the repository {git} with something in it \
                 that the owner's own git could start or write through: {why}. It was moved away, \
                 to {}. A plain `git init` stays.\n",
                to.display()
            )
        }
        None => {
            tracing::error!(path = %git, why, "sandbox: a planted repository was NOT moved away");
            format!(
                "\n[regent sandbox] this command made the repository {git} with something in it \
                 that the owner's own git could start or write through: {why}. It could NOT be \
                 moved away. Don't run git there or open the folder in an editor until the owner \
                 has checked it.\n"
            )
        }
    }
}

#[cfg(test)]
#[path = "tests/repositories.rs"]
mod tests;
