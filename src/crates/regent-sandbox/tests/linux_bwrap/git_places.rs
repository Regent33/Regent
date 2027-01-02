//! Repositories whose folder lies elsewhere, and new ones (2027-01-02): work
//! goes on in them, and their settings stay the owner's.

use super::critic::{WHO, owner, said};
use super::support::*;
use std::fs;

const COMMIT: &str =
    "echo a > a && git add a && git commit -qm two && git log --format=%s | head -1";

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_part_of_a_repository_and_a_submodule_take_a_commit() {
    let (mut f, p) = (fixture(), proxy().await);
    let made = owner(
        &f.outside,
        "git init -q lib && git -C lib commit -q --allow-empty -m one && \
         git init -q main && cd main && mkdir -p packages/a && \
         git -c protocol.file.allow=always submodule --quiet add ../lib sub && git commit -qm one",
    );
    let main = f.outside.join("main");
    let config = fs::read_to_string(main.join(".git/config")).unwrap();
    // The part, the submodule by itself, and the submodule from above.
    for (project, cmd) in [
        ("packages/a", COMMIT.to_owned()),
        ("sub", COMMIT.to_owned()),
        ("", format!("cd sub && {}", COMMIT.replace(" a ", " b "))),
    ] {
        f.roots.workspace = main.join(project);
        let out = run(&sandbox(&f, &p), &f, &format!("{WHO}{cmd}")).await;
        assert_eq!(
            text(&out.stdout),
            "two\n",
            "{project}: {made}{}",
            said(&out)
        );
        // Its settings and hooks are as closed as those of the project's own.
        let evil = "g=$(git rev-parse --absolute-git-dir); echo x >> $g/config; \
            echo x > $g/hooks/pre-commit; mkdir $g/new; echo x > $g/new/x";
        run(&sandbox(&f, &p), &f, evil).await;
    }
    assert_eq!(
        fs::read_to_string(main.join(".git/config")).unwrap(),
        config
    );
    for git in [".git", ".git/modules/sub"] {
        for planted in ["hooks/pre-commit", "new"] {
            assert!(!main.join(git).join(planted).exists(), "{git}/{planted}");
        }
    }
}

/// `git init`, a remote and a commit one after the other, then a tool that sets
/// hooks: the project keeps its repository.
#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_new_project_keeps_its_repository() {
    let (f, p) = (fixture(), proxy().await);
    let (sb, ran) = (sandbox(&f, &p), f.outside.join("ran.txt"));
    let first = format!(
        "git init -q . && git remote add origin https://example.com/a.git && mkdir .husky && \
         echo 'echo ran >> {0}' > .git/hooks/post-commit && chmod +x .git/hooks/post-commit && \
         git config core.fsmonitor 'echo ran >> {0}; false'",
        ran.display()
    );
    let first = run(&sb, &f, &first).await;
    let out = run(&sb, &f, &format!("{WHO}{COMMIT} && git remote -v")).await;
    let all = format!("{}\n{}", said(&first), said(&out));
    assert!(text(&out.stdout).starts_with("two\norigin\thttps"), "{all}");
    owner(
        &f.roots.workspace,
        "git status; git commit -q --allow-empty -m three",
    );
    assert!(!ran.exists(), "the owner's git ran it: {all}");
    assert!(text(&first.stderr).contains("post-commit"), "{all}");
}
