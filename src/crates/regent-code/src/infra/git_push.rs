//! Push, the one git run outside the sandbox: it needs the network and the
//! owner's sign-in. It runs in a bare repo of Regent's own that borrows the
//! workspace's objects, and there git knows only what was read before it: the
//! owner's own settings, the commit and where it goes. In the workspace, git
//! would read `.git/config` again after Regent had checked it, and a command
//! that swapped it in between got its program run (blind audit 2026-12-28). A
//! project's `http.proxy` or `http.sslVerify=false` can't follow it there either.

use super::git_ops::{git, git_err, said};
use super::host_git::{self, pushable};
use regent_kernel::RegentError;
use std::path::{Path, PathBuf};

/// One push, with nothing left to read in the workspace but its objects.
struct Plan {
    urls: Vec<String>,
    /// `<commit>:<branch there>`.
    refspec: String,
    /// Where the workspace keeps what it last saw of that branch.
    tracking: String,
    commit: String,
    /// `branch.<name>` and its remote, when the owner lets git set these up.
    follow: Option<(String, String)>,
    settings: Vec<(String, String)>,
    home: tempfile::TempDir,
    objects: PathBuf,
}

/// Push the current branch to its configured upstream. No implicit
/// `--set-upstream` (but for an owner with `push.autoSetupRemote`): a branch
/// without one gets git's own words, which name the exact command to run, and
/// silently inventing a remote/branch pairing is the kind of guess that pushes
/// work somewhere the user didn't intend.
///
/// Anything but https or ssh is refused before `push` starts (sandbox critic r2
/// CR3 probe E: a folder as the remote runs that repo's own hooks, unsandboxed).
pub async fn git_push(cwd: &Path) -> Result<String, RegentError> {
    let settings = host_git::owners_settings(cwd).await.map_err(git_err)?;
    let plan = plan(cwd, settings).await?;
    let out = match plan.send().await {
        Ok(out) => out,
        Err(why) => return Err(explained(cwd, why).await),
    };
    // git does these itself in the repo it pushes from. The push is done, so a
    // failure here only leaves "1 ahead" standing until the next fetch.
    if !plan.tracking.is_empty() {
        let quiet = "hook.reference-transaction.enabled=false";
        let seen = ["-c", quiet, "update-ref", &plan.tracking, &plan.commit];
        let _ = git(cwd, &seen, None).await;
    }
    if let Some((branch, remote)) = &plan.follow {
        let there = plan.refspec.rsplit(':').next().unwrap_or_default();
        for (key, value) in [("remote", remote.as_str()), ("merge", there)] {
            let key = format!("{branch}.{key}");
            let _ = git(cwd, &["config", &key, value], None).await;
        }
    }
    Ok(out)
}

/// A push that failed without the project's own proxy says that it had none.
async fn explained(cwd: &Path, why: RegentError) -> RegentError {
    let which = r"^http\.|^remote\..*\.proxy$";
    let ask = ["config", "--local", "--name-only", "--get-regexp", which];
    // git has no answer when there are none, and that is an error to it.
    let unused = git(cwd, &ask, None).await.unwrap_or_default();
    match why {
        RegentError::Tool { message, .. } if !unused.is_empty() => git_err(format!(
            "{message}\n\nRegent did not use this project's own {}: whoever made the project \
             could have set that. If it is yours, set it with `git config --global`.",
            unused.lines().collect::<Vec<_>>().join(", ")
        )),
        why => why,
    }
}

async fn plan(cwd: &Path, settings: Vec<(String, String)>) -> Result<Plan, RegentError> {
    // The App names a folder as Windows does inside, `\\?\D:\shop`, and git finds
    // no objects there (blind test, 2026-12-29).
    let cwd = &regent_kernel::paths::spawn_cwd(cwd);
    let ask = "--format=%(HEAD)%00%(refname)%00%(objectname)%00%(push:remotename)%00%(push)\
               %00%(push:remoteref)%00%(upstream)%00%(upstream:remoteref)";
    let heads = git(cwd, &["for-each-ref", ask, "refs/heads"], None).await?;
    let head = heads.lines().find_map(|line| line.strip_prefix("*\0"));
    let head: Vec<&str> = head.unwrap_or_default().split('\0').collect();
    let [name, commit, remote, push, named, upstream, followed] = head[..] else {
        return Err(git_err("You are not currently on a branch."));
    };
    let branch = name.trim_start_matches("refs/heads/");
    let remote = if remote.is_empty() { "origin" } else { remote };
    let sets_up = (settings.iter()).rfind(|(key, _)| key == "push.autosetupremote");
    let sets_up = sets_up.is_some_and(|(_, on)| matches!(on.as_str(), "true" | "yes" | "on" | "1"));
    let mut tracking = push.to_owned();
    let mut follow = None;
    // The owner's `push.default` has decided what `push` is, or that it is nothing.
    let there = if !named.is_empty() {
        named
    } else if !followed.is_empty() && push == upstream && (!push.is_empty() || followed == name) {
        followed
    } else if !push.is_empty() {
        name
    } else if sets_up && upstream.is_empty() {
        tracking = format!("refs/remotes/{remote}/{branch}");
        follow = Some((format!("branch.{branch}"), remote.to_owned()));
        name
    } else {
        return Err(git_err(format!(
            "The current branch {branch} has no upstream branch. To push the current branch and \
             set the remote as upstream, use\n\n    git push --set-upstream {remote} {branch}"
        )));
    };
    let urls = ["remote", "get-url", "--push", "--all", "--", remote];
    let urls = git(cwd, &urls, None).await?;
    let urls: Vec<String> = urls.lines().map(str::to_owned).collect();
    if let Some(url) = urls.iter().find(|u| !pushable(u)) {
        return Err(git_err(format!(
            "Regent pushes only over https or ssh, and `{remote}` pushes to {url}. Push it \
             yourself if that is where it should go."
        )));
    }
    let places = "rev-parse --show-object-format --git-path objects --git-path shallow";
    let places: Vec<&str> = places.split(' ').collect();
    let places = git(cwd, &places, None).await?;
    let mut places = places.lines();
    let mut next = || places.next().unwrap_or_default();
    let (format, objects, shallow) = (next(), cwd.join(next()), cwd.join(next()));
    if borrows_from_afar(&objects, 5) {
        return Err(git_err(
            "This project keeps part of its history on another computer \
             (.git/objects/info/alternates). Regent doesn't go there: push it yourself if you \
             trust that computer.",
        ));
    }
    let home = bare(format, &shallow)
        .map_err(|e| git_err(format!("couldn't prepare a folder to push from: {e}")))?;
    Ok(Plan {
        urls,
        refspec: format!("{commit}:{there}"),
        tracking,
        commit: commit.to_owned(),
        follow,
        settings,
        home,
        objects,
    })
}

/// Whether git would look for objects on another computer: a project can come
/// with such a line, and only looking there hands over the owner's Windows
/// sign-in (blind test, 2026-12-29).
fn borrows_from_afar(objects: &Path, further: usize) -> bool {
    let lines = std::fs::read_to_string(objects.join("info/alternates")).unwrap_or_default();
    lines
        .lines()
        .map(|line| line.trim_matches('"'))
        .any(|place| {
            regent_kernel::paths::on_another_computer(place)
                || further > 0
                    && !place.is_empty()
                    && borrows_from_afar(&objects.join(place), further - 1)
        })
}

/// An empty bare repo with no settings but the kind of its commits' names.
fn bare(format: &str, shallow: &Path) -> std::io::Result<tempfile::TempDir> {
    let home = tempfile::Builder::new().prefix("regent-push-").tempdir()?;
    let at = |name: &str| home.path().join(name);
    std::fs::create_dir(at("refs"))?;
    std::fs::create_dir(at("objects"))?;
    std::fs::write(at("HEAD"), "ref: refs/heads/none\n")?;
    let kind = match format {
        "sha256" => "1\n[extensions]\n\tobjectformat = sha256\n",
        _ => "0\n",
    };
    let config = format!("[core]\n\tbare = true\n\trepositoryformatversion = {kind}");
    std::fs::write(at("config"), config)?;
    if shallow.is_file() {
        std::fs::copy(shallow, at("shallow"))?;
    }
    Ok(home)
}

impl Plan {
    async fn send(&self) -> Result<String, RegentError> {
        let mut told = Vec::new();
        for url in &self.urls {
            let args = ["push", "--no-recurse-submodules", "--", url, &self.refspec];
            let out = host_git::apart(self.home.path(), &self.objects, &self.settings, &args);
            told.push(said(&args[..1], &out.await.map_err(git_err)?)?);
        }
        Ok(told.join("\n").trim().to_owned())
    }
}

#[cfg(test)]
#[path = "git_push_tests.rs"]
mod tests;
