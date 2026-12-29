//! Unit tests for `rea_setup` (file-size rule; #[path]). A fake command
//! runner stands in for npm: nothing here installs or runs anything.

use super::rig::{Fake, failed, out, rig, view_args};
use super::*;
use crate::domain::contracts::ApprovalDecision;

#[tokio::test]
async fn an_untrusted_session_is_refused_before_anything_runs() {
    let r = rig(Fake::new(vec![]), ApprovalDecision::Approve);
    let ctx = r.ctx.clone().untrusted();
    let text = r.tool.execute(json!({}), &ctx).await.unwrap();
    assert!(text.contains("\"error\""), "{text}");
    assert!(r.fake.calls().is_empty());
    assert!(r.approver.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_missing_npm_or_node_is_named_and_nothing_runs() {
    for missing in ["npm", "node"] {
        let r = rig(Fake::without(missing, vec![]), ApprovalDecision::Approve);
        let v = r.run().await;
        let error = v["error"].as_str().unwrap();
        assert!(error.contains(missing), "{error}");
        assert!(r.fake.calls().is_empty(), "no command without {missing}");
    }
}

#[tokio::test]
async fn a_pre_release_or_odd_answer_from_the_registry_is_refused() {
    for answer in ["7.0.0-beta.1", "latest", "7.0", "7.0.0+build", "7.x.0", ""] {
        let r = rig(Fake::new(vec![out(answer)]), ApprovalDecision::Approve);
        let v = r.run().await;
        assert!(v["error"].is_string(), "{answer:?} accepted: {v}");
        assert_eq!(r.fake.calls().len(), 1, "only the lookup ran");
        assert!(r.approver.asked.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_failed_lookup_says_so() {
    let r = rig(
        Fake::new(vec![failed("ENOTFOUND")]),
        ApprovalDecision::Approve,
    );
    let v = r.run().await;
    assert!(v["error"].as_str().unwrap().contains("ENOTFOUND"), "{v}");
    assert_eq!(r.fake.calls().len(), 1);
}

#[tokio::test]
async fn a_denied_approval_installs_nothing() {
    let r = rig(Fake::new(vec![out("7.0.0\n")]), ApprovalDecision::Deny);
    let v = r.run().await;
    assert!(v["error"].as_str().unwrap().contains("denied"), "{v}");
    let calls = r.fake.calls();
    assert_eq!(calls.len(), 1, "only the version lookup, no install");
    assert_eq!(calls[0].1, view_args());
}

#[tokio::test]
async fn approval_names_the_exact_version_and_the_install_uses_it() {
    let fake = Fake::new(vec![out("7.0.0\n"), out(""), out("7.0.0\n")]);
    let r = rig(fake, ApprovalDecision::Approve);
    let v = r.run().await;

    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["version"], "7.0.0");
    assert_eq!(v["cli_path"], r.cli().to_string_lossy().as_ref());
    assert_eq!(
        r.approver.asked.lock().unwrap().clone(),
        [(
            "setup_rea".to_owned(),
            "install rea-agents 7.0.0 into $REGENT_HOME/tools/rea".to_owned(),
            "developer tool".to_owned()
        )]
    );
    let calls = r.fake.calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].1, view_args());
    let prefix = r.prefix().to_string_lossy().into_owned();
    let install: Vec<String> = [
        "install",
        "--prefix",
        &prefix,
        "rea-agents@7.0.0",
        "--no-fund",
        "--no-audit",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(calls[1].1, install);
    assert_eq!(calls[1].2, Duration::from_secs(300), "5 minute limit");
    assert_eq!(calls[2].0, r.cli().to_string_lossy().as_ref());
    assert_eq!(r.arg_strs(2), ["--version"]);
}

#[tokio::test]
async fn already_installed_at_the_latest_is_not_reinstalled_or_asked_about() {
    let r = rig(
        Fake::new(vec![out("7.0.0\n"), out("rea 7.0.0\n")]),
        ApprovalDecision::Deny,
    );
    r.install_cli();
    let v = r.run().await;

    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["version"], "7.0.0");
    assert_eq!(v["already_installed"], true);
    assert_eq!(v["cli_path"], r.cli().to_string_lossy().as_ref());
    let calls = r.fake.calls();
    assert_eq!(calls.len(), 2, "the lookup and --version only");
    assert!(r.approver.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_older_install_asks_to_upgrade_the_same_way() {
    let fake = Fake::new(vec![
        out("7.0.0\n"),
        out("6.9.1\n"),
        out(""),
        out("7.0.0\n"),
    ]);
    let r = rig(fake, ApprovalDecision::Approve);
    r.install_cli();
    let v = r.run().await;

    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["version"], "7.0.0");
    let asked = r.approver.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "setup_rea");
    assert!(asked[0].1.contains("6.9.1") && asked[0].1.contains("7.0.0"));
    assert!(
        asked[0].1.starts_with("upgrade rea-agents"),
        "{}",
        asked[0].1
    );
    assert_eq!(r.fake.calls().len(), 4);
}

#[tokio::test]
async fn a_failed_install_reports_what_npm_said_and_a_dead_cli_is_not_ok() {
    let r = rig(
        Fake::new(vec![out("7.0.0"), failed("EACCES: permission denied")]),
        ApprovalDecision::Approve,
    );
    let v = r.run().await;
    assert!(v["error"].as_str().unwrap().contains("EACCES"), "{v}");

    let r = rig(
        Fake::new(vec![out("7.0.0"), out(""), failed("cannot start")]),
        ApprovalDecision::Approve,
    );
    let v = r.run().await;
    assert!(v["error"].is_string() && v["ok"].is_null(), "{v}");
}

#[test]
fn only_plain_three_part_versions_count_as_stable() {
    assert_eq!(stable_version(" 7.0.12\n"), Some((7, 0, 12)));
    for bad in [
        "7.0.0-rc.1",
        "7.0",
        "v7.0.0",
        "7.0.0.1",
        "a.b.c",
        "7.0.0\n7.0.1",
        "",
    ] {
        assert_eq!(stable_version(bad), None, "{bad:?}");
    }
    assert_eq!(version_in("rea 7.1.2 (node 22)"), Some((7, 1, 2)));
    assert_eq!(version_in("no number"), None);
}

#[test]
fn the_real_runner_finds_nothing_that_is_not_there() {
    assert!(!SystemRunner.on_path("definitely-not-a-real-program-xyz"));
}
