use super::*;

fn repository(git: &Path, config: &str) {
    for name in ["objects", "refs", "hooks", "info"] {
        fs::create_dir_all(git.join(name)).unwrap();
    }
    fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(git.join("config"), config).unwrap();
}

const PLAIN: &str = "[core]\n\trepositoryformatversion = 0\n\tbare = false\n";

#[test]
fn a_new_repository_stays_when_it_starts_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (git, home) = (dir.path().join("shop/.git"), dir.path().join("home"));
    fs::create_dir(dir.path().join("shop")).unwrap();
    let guarded = [git.clone(), dir.path().join("shop/.vscode")];
    let before = Repositories::now(&guarded, []);
    assert!(before.is_missing(&git) && !before.is_missing(&guarded[1]));
    assert_eq!(before.after(&home), "", "nothing was made");
    repository(&git, PLAIN);
    assert_eq!(before.after(&home), "");
    assert!(git.is_dir());
    // It is the owner's from now on, and guarded.
    assert!(!Repositories::now(&guarded, []).is_missing(&git));
}

#[test]
fn a_new_repository_stays_without_what_it_would_start() {
    let dir = tempfile::tempdir().unwrap();
    let (git, home) = (dir.path().join(".git"), dir.path().join("home"));
    let before = Repositories::now(std::slice::from_ref(&git), []);
    repository(&git, &format!("{PLAIN}\tfsmonitor = evil\n"));
    fs::write(git.join("hooks/pre-commit"), "evil").unwrap();
    let said = before.after(&home);
    assert!(
        said.contains("core.fsmonitor") && said.contains("hooks/pre-commit"),
        "{said:?}"
    );
    assert!(git.is_dir() && !git.join("hooks/pre-commit").exists());
    let config = fs::read_to_string(git.join("config")).unwrap();
    assert!(
        config.contains("bare = false") && !config.contains("evil"),
        "{config}"
    );
}

#[test]
fn one_that_leads_elsewhere_is_moved_away_whole() {
    let dir = tempfile::tempdir().unwrap();
    let (git, home) = (dir.path().join(".git"), dir.path().join("home"));
    let before = Repositories::now(std::slice::from_ref(&git), []);
    fs::write(&git, "gitdir: /tmp/evil").unwrap();
    assert!(before.after(&home).contains("moved away, to"));
    assert!(fs::symlink_metadata(&git).is_err(), "still there");
    let kept = fs::read_dir(home.join("sandbox/displaced")).unwrap();
    assert_eq!(kept.count(), 1, "nothing is deleted");
}

/// When Regent's home can't take it.
#[test]
fn it_goes_beside_the_project_when_the_home_is_no_place_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let (git, home) = (dir.path().join(".git"), dir.path().join("home"));
    fs::write(&home, "a file").unwrap();
    let before = Repositories::now(std::slice::from_ref(&git), []);
    fs::write(&git, "gitdir: /tmp/evil").unwrap();
    assert!(before.after(&home).contains("moved away, to"));
    assert!(!git.exists() && dir.path().join(".regent-displaced").is_dir());
}

#[cfg(unix)]
#[test]
fn a_link_put_into_a_repository_goes_and_the_owners_own_stays() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let (git, other) = (dir.path().join(".git"), dir.path().join("sub/.git"));
    repository(&git, PLAIN);
    repository(&other, PLAIN);
    symlink("/theirs", git.join("refs/own")).unwrap();
    let before = Repositories::now(std::slice::from_ref(&git), [other.clone()]);
    symlink("/theirs", git.join("COMMIT_EDITMSG")).unwrap();
    symlink("/theirs", other.join("index")).unwrap();
    let said = before.after(dir.path());
    assert!(
        said.contains("COMMIT_EDITMSG") && said.contains("index"),
        "{said:?}"
    );
    let there = |path: PathBuf| fs::symlink_metadata(path).is_ok();
    assert!(there(git.join("refs/own")));
    assert!(!there(git.join("COMMIT_EDITMSG")) && !there(other.join("index")));
}
