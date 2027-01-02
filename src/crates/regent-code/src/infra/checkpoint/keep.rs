//! Before a red run is taken back, all it changed is kept in git. Two repairs
//! that didn't help say little about the hours of work before them.

use super::GitCheckpoint;
use crate::infra::git_ops::scratch;
use regent_kernel::RegentError;

impl GitCheckpoint {
    /// How many files here differ from the last commit, or were never in one.
    /// `None` outside a git repo.
    pub async fn open_files(&self) -> Option<usize> {
        let status = ["status", "--porcelain", "-uall", "--ignore-submodules=all"];
        Some(self.git(&status).await.ok()?.lines().count())
    }

    /// The state since snapshot `id`, for [`Checkpoint::bring_back`]. The folder
    /// stays as it is.
    ///
    /// [`Checkpoint::bring_back`]: crate::application::Checkpoint::bring_back
    pub async fn keep_as_it_is(&self, id: &str) -> Result<Option<String>, RegentError> {
        let new = self.new_since_snapshot().await?;
        self.keep(id, &new).await
    }

    /// A kept state nobody needs any more.
    pub async fn forget(&self, kept: &str) {
        let at = format!("refs/{kept}");
        if let Err(why) = self.git(&["update-ref", "-d", &at]).await {
            tracing::warn!(%why, kept, "a kept state stays");
        }
    }

    /// The folder as it is now, under `regent/kept-…`: a name git knows, that
    /// isn't a branch and so never goes along with a push. `None` when nothing
    /// changed since `id`. `new` are the run's own new files; the owner's stay
    /// where they are and need no copy.
    pub(super) async fn keep(
        &self,
        id: &str,
        new: &[String],
    ) -> Result<Option<String>, RegentError> {
        let kept = self.commit(id, new).await;
        // What the run staged is a new file again, and goes like the others.
        let index = self.git(&["reset", "-q", "--", "."]).await;
        let kept = kept?;
        index?;
        Ok(kept)
    }

    async fn commit(&self, id: &str, new: &[String]) -> Result<Option<String>, RegentError> {
        let changed = "diff --name-only -z --relative --no-ext-diff --no-textconv \
                       --ignore-submodules=all";
        let changed: Vec<&str> = changed.split_whitespace().collect();
        let changed = self.git(&changed).await?;
        let paths = changed.split('\0').chain(new.iter().map(String::as_str));
        let paths = paths.filter(|path| !path.is_empty());
        // By name: `[1].txt` is no pattern. And never on the command line.
        let specs: String = paths.map(|path| format!(":(literal){path}\0")).collect();
        if !specs.is_empty() {
            let specs = scratch(&specs)?;
            let from = format!("--pathspec-from-file={}", specs.display());
            let add = ["add", "-A", &from, "--pathspec-file-nul"];
            self.git(&add).await?;
        }
        let differs = ["diff", "--cached", "--name-only", "--no-ext-diff"];
        let differs = [&differs[..], &["--ignore-submodules=all", id, "--", "."]].concat();
        if self.git(&differs).await?.is_empty() {
            return Ok(None);
        }
        let tree = self.git(&["write-tree"]).await?;
        // A project may have no name set for its commits.
        let who = [
            "-c",
            "user.name=Regent",
            "-c",
            "user.email=regent@localhost",
        ];
        let what = "Taken back by Regent: the tests stayed red";
        let commit = ["commit-tree", &tree, "-p", "HEAD", "-m", what];
        let commit = self.git(&[&who[..], &commit].concat()).await?;
        let name = format!("regent/kept-{}", commit.get(..8).unwrap_or(&commit));
        let at = format!("refs/{name}");
        self.git(&["update-ref", &at, &commit]).await?;
        Ok(Some(name))
    }
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;
