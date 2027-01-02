//! The profile's rules for git folders elsewhere, and for folders that could be
//! moved. Split from `profile.rs` (file-size rule).

use super::*;

/// A package of a monorepo, a second worktree and a submodule have their git
/// folder elsewhere.
#[test]
fn only_gits_data_is_open_in_a_git_folder_outside() {
    let git = [
        p("/Users/u/mono/.git"),
        p("/Users/u/sup/.git/modules/sub"),
        p("/odd/a\" (x"),
    ];
    let pr = profile(&Opens {
        git: &git,
        ..opens(&[p("/Users/u/mono/app")], &[])
    });
    let data = lines(&pr, "objects|");
    assert_eq!(
        data.len(),
        2,
        "a name that needs quoting opens nothing: {data:?}"
    );
    assert!(data[0].contains(&format!("(subpath {})", param(&pr, "/Users/u/mono/.git"))));
    assert!(data[0].contains(r#"(regex #"/\.git/("#) && data[1].contains(r#"(regex #"/sub/("#));
}

/// Moved away and back, a folder came with what its path had kept out.
#[test]
fn every_folder_on_the_way_to_a_rule_keeps_its_place() {
    let at = |name: &str| p(&format!("/Users/u/work{name}"));
    let pr = profile(&Opens {
        protected: &[at("/.git"), at("/a/shop/.git")],
        ..opens(
            &[at(""), p(TURN), at("/b/out")],
            &[at("/c/key"), p("/Users/u/.ssh")],
        )
    });
    let rules = lines(&pr, "file-write-unlink");
    let kept = ["", "/a/shop", "/a", "/b", "/b/out", "/c"].map(at);
    for path in kept.iter().chain([&p(TURN)]) {
        let literal = format!("(literal {})", param(&pr, path.to_str().unwrap()));
        assert!(
            rules[0].contains(&literal),
            "{path:?} can be moved: {rules:?}"
        );
    }
    assert_eq!(rules[0].matches("(literal").count(), 7, "{rules:?}");
    assert!(rules[0].starts_with("(deny file-write-unlink file-write-create "));
    // Nothing that is allowed after it opens that again.
    let (_, after) = pr.text.split_once("(deny file-write-unlink").unwrap();
    assert!(!after.contains("(allow file-write"), "{after}");
}
