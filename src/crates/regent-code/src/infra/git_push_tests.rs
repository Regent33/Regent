//! A push delivers with the owner's settings, and with nothing the project's
//! own settings say, whenever they say it.

use super::*;
use crate::infra::host_git::r2::upstream;
use crate::infra::host_git::tests::{marker, ran, repo, setup, stdout};
use std::net::TcpListener;

fn on(settings: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(k, v): &(&str, &str)| ((*k).to_owned(), (*v).to_owned());
    settings.iter().map(owned).collect()
}

/// w3 #11: `.git/config` swapped after the check got its program run.
#[tokio::test]
async fn settings_planted_after_the_check_never_run_and_the_push_arrives() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    assert!(setup(dir.path(), &["init", "--bare", "-q", "there.git"]));
    let there = dir.path().join("there.git");
    let slashed = |p: &Path| p.display().to_string().replace('\\', "/");
    // The owner's ssh, as this test has it: it goes to the folder beside.
    let ssh = dir.path().join("ssh.sh");
    let line = format!("exec git receive-pack '{}'\n", slashed(&there));
    std::fs::write(&ssh, line).unwrap();
    let ssh = format!("sh '{}'", slashed(&ssh));
    let settings = on(&[("core.sshcommand", &ssh), ("ssh.variant", "simple")]);
    upstream(&root, "ssh://there/x.git");

    // The App's own way to name the folder: no push worked with it.
    let told = root.display().to_string();
    let named = match cfg!(windows) && !told.starts_with(r"\\") {
        true => PathBuf::from(format!(r"\\?\{told}")),
        false => root.clone(),
    };
    let plan = plan(&named, settings).await.unwrap();
    let evil = format!("{}; false", marker(&out, "ran.txt"));
    for key in ["core.sshCommand", "credential.helper", "hook.x.command"] {
        assert!(setup(&root, &["config", key, &evil]), "{key}");
    }
    assert!(setup(&root, &["config", "hook.x.event", "pre-push"]));
    plan.send().await.expect("the push arrives");

    assert!(ran(&out).is_empty(), "ran: {:?}", ran(&out));
    let branch = stdout(&root, &["branch", "--show-current"]);
    let ours = stdout(&root, &["rev-parse", "HEAD"]);
    assert_eq!(stdout(&there, &["rev-parse", &branch]), ours);
    assert_eq!(plan.tracking, format!("refs/remotes/origin/{branch}"));
}

/// Finding 7: a project unpacked with its `.git` folder sent the push, and
/// with it the owner's sign-in, through a stranger's proxy, unchecked.
#[tokio::test]
async fn a_projects_proxy_and_certificate_settings_count_for_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, _)) = repo(dir.path()) else {
        return;
    };
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    proxy.set_nonblocking(true).unwrap();
    let at = format!("http://{}", proxy.local_addr().unwrap());
    upstream(&root, "https://127.0.0.1:9/x.git");
    for (key, value) in [
        ("http.proxy", at.as_str()),
        ("http.sslVerify", "false"),
        ("http.https://127.0.0.1:9.proxy", &at),
        ("remote.origin.proxy", &at),
    ] {
        assert!(setup(&root, &["config", key, value]), "{key}");
    }
    let err = git_push(&root).await.unwrap_err().to_string();
    assert!(proxy.accept().is_err(), "the push went to the proxy");
    assert!(err.contains("127.0.0.1"), "git tried the remote: {err}");
    // An owner who set a proxy for this project alone hears why it isn't used.
    for unused in ["http.proxy", "http.sslverify", "remote.origin.proxy"] {
        assert!(err.contains(unused), "{unused}: {err}");
    }
}

#[tokio::test]
async fn a_branch_without_an_upstream_needs_the_owners_word() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, _)) = repo(dir.path()) else {
        return;
    };
    assert!(setup(&root, &["remote", "add", "origin", "ssh://there/x"]));
    let branch = stdout(&root, &["branch", "--show-current"]);
    let Err(why) = plan(&root, Vec::new()).await else {
        panic!("pushed to a branch nobody named");
    };
    let command = format!("git push --set-upstream origin {branch}");
    assert!(why.to_string().contains(&command), "{why}");
    // An owner who told git to do that everywhere gets it here too.
    let settings = on(&[("push.autosetupremote", "true")]);
    let plan = plan(&root, settings).await.unwrap();
    assert!(plan.refspec.ends_with(&format!(":refs/heads/{branch}")));
    let follow = (format!("branch.{branch}"), "origin".to_owned());
    assert_eq!(plan.follow, Some(follow));
}

/// A project that names somebody's share as a place for its history.
#[test]
fn history_on_another_computer_is_not_fetched() {
    let dir = tempfile::tempdir().unwrap();
    let lends = |name: &str, line: &str| {
        let info = dir.path().join(name).join("info");
        std::fs::create_dir_all(&info).unwrap();
        std::fs::write(info.join("alternates"), format!("{line}\n")).unwrap();
        dir.path().join(name)
    };
    let afar = lends("a", "//thief/share/objects");
    assert!(borrows_from_afar(&afar, 5));
    assert!(borrows_from_afar(&lends("b", "../a"), 5));
    assert!(!borrows_from_afar(&lends("c", "../d"), 5));
    assert!(!borrows_from_afar(&lends("e", "../e"), 5), "a circle ends");
}
