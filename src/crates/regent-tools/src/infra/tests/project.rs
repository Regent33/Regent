use super::*;
use crate::DenyAll;
use crate::domain::contracts::ToolExecutor;
use crate::infra::files::ReadFileTool;
use serde_json::json;
use std::fs;
use std::sync::Arc;

fn put(root: &Path, files: &[&str]) {
    for file in files {
        let at = root.join(file);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, format!("rules of {file}")).unwrap();
    }
}

/// Names from `root`, with `/`.
fn names(root: &Path, all: &[PathBuf]) -> Vec<String> {
    let short = |at: &PathBuf| {
        at.strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/")
    };
    all.iter().map(short).collect()
}

#[test]
fn rules_come_from_the_top_down_and_regents_own_come_last() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(
        root,
        &["AGENTS.md", "CLAUDE.md", "REGENT.md", ".regent/REGENT.md"],
    );
    assert_eq!(names(root, &rules_for(root)), ["AGENTS.md", "REGENT.md"]);

    // `CLAUDE.md` stands in, and so does the one in the folder.
    fs::remove_file(root.join("AGENTS.md")).unwrap();
    fs::remove_file(root.join("REGENT.md")).unwrap();
    assert_eq!(
        names(root, &rules_for(root)),
        ["CLAUDE.md", ".regent/REGENT.md"]
    );

    // A part of a repository goes by the rules above it as well.
    let part = root.join("packages/app");
    put(root, &[".git/HEAD", "packages/app/AGENTS.md"]);
    let all = names(root, &rules_for(&part));
    assert_eq!(
        all,
        ["CLAUDE.md", ".regent/REGENT.md", "packages/app/AGENTS.md"]
    );
    // Without a repository only the folder itself counts: above it lies
    // whatever else is on the disk.
    fs::remove_dir_all(root.join(".git")).unwrap();
    assert_eq!(names(root, &rules_for(&part)), ["packages/app/AGENTS.md"]);
}

#[tokio::test]
async fn a_folders_own_rules_are_named_once_when_something_in_it_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    put(
        &root,
        &[
            "AGENTS.md",
            "a.txt",
            "api/REGENT.md",
            "api/v1/x.rs",
            "api/v1/y.rs",
        ],
    );
    let ctx = ToolContext::new(root, Arc::new(DenyAll));
    let read = async |path: &str| {
        ReadFileTool
            .execute(json!({ "path": path }), &ctx)
            .await
            .unwrap()
    };
    let hint = "rules of its own";
    assert!(
        !read("a.txt").await.contains(hint),
        "the folder's own are known"
    );
    let first = read("api/v1/x.rs").await;
    assert!(
        first.contains(hint) && first.contains("REGENT.md"),
        "{first}"
    );
    assert!(!read("api/v1/y.rs").await.contains(hint), "said twice");
    // Reading the rules themselves needs no hint at them.
    let ctx = ToolContext::new(ctx.cwd.clone(), Arc::new(DenyAll));
    let rules = ReadFileTool
        .execute(json!({ "path": "api/REGENT.md" }), &ctx)
        .await
        .unwrap();
    assert!(!rules.contains(hint), "{rules}");
}

#[test]
fn a_project_has_one_name_from_everywhere_in_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(
        root,
        &[
            "shop/.git/HEAD",
            "shop/src/a.rs",
            "shop/.git/worktrees/fix/HEAD",
            "fix/a.rs",
            "plain/a.txt",
        ],
    );
    let shop = name_of(&root.join("shop"));
    assert!(shop.ends_with("/shop") && !shop.contains('\\'), "{shop}");
    assert_eq!(name_of(&root.join("shop/src")), shop);
    let link = format!(
        "gitdir: {}\n",
        root.canonicalize()
            .unwrap()
            .join("shop/.git/worktrees/fix")
            .display()
    );
    fs::write(root.join("fix/.git"), link).unwrap();
    assert_eq!(name_of(&root.join("fix")), shop, "a second worktree");
    assert!(name_of(&root.join("plain")).ends_with("/plain"));
}
