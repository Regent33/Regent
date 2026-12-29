use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

fn ctx(dir: &std::path::Path) -> ToolContext {
    ToolContext::new(dir.to_path_buf(), Arc::new(DenyAll))
}

#[tokio::test]
async fn add_update_delete_in_one_patch() {
    let dir = tempfile::tempdir().unwrap();
    tokio::fs::write(dir.path().join("edit.txt"), "alpha\nold\nbeta")
        .await
        .unwrap();
    tokio::fs::write(dir.path().join("gone.txt"), "x")
        .await
        .unwrap();
    let patch = "*** Begin Patch\n\
                 *** Add File: new.txt\n\
                 +fresh\n\
                 *** Update File: edit.txt\n\
                 @@\n\
                  alpha\n\
                 -old\n\
                 +new\n\
                 *** Delete File: gone.txt\n\
                 *** End Patch";
    let out = ApplyPatchTool
        .execute(json!({"patch": patch}), &ctx(dir.path()))
        .await
        .unwrap();
    assert!(out.contains("\"ok\":true"), "got: {out}");
    assert_eq!(
        tokio::fs::read_to_string(dir.path().join("new.txt"))
            .await
            .unwrap(),
        "fresh"
    );
    assert_eq!(
        tokio::fs::read_to_string(dir.path().join("edit.txt"))
            .await
            .unwrap(),
        "alpha\nnew\nbeta"
    );
    assert!(!dir.path().join("gone.txt").exists(), "deleted");
}

#[tokio::test]
async fn unmatched_hunk_errors_and_reports_progress() {
    let dir = tempfile::tempdir().unwrap();
    tokio::fs::write(dir.path().join("f.txt"), "real")
        .await
        .unwrap();
    let patch = "*** Begin Patch\n\
                 *** Update File: f.txt\n\
                 @@\n\
                 -notthere\n\
                 +x\n\
                 *** End Patch";
    let out = ApplyPatchTool
        .execute(json!({"patch": patch}), &ctx(dir.path()))
        .await
        .unwrap();
    assert!(out.contains("not found"), "got: {out}");
}

// A Windows checkout is CRLF; hunk lines were joined with LF, so every
// multi-line hunk was "not found".
#[tokio::test]
async fn a_multi_line_hunk_applies_to_a_crlf_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("w.txt");
    tokio::fs::write(&path, "alpha\r\nold\r\nbeta\r\n")
        .await
        .unwrap();
    let patch =
        "*** Begin Patch\n*** Update File: w.txt\n@@\n alpha\n-old\n+new\n beta\n*** End Patch";
    let out = ApplyPatchTool
        .execute(json!({"patch": patch}), &ctx(dir.path()))
        .await
        .unwrap();
    assert!(out.contains("\"ok\":true"), "got: {out}");
    assert_eq!(
        tokio::fs::read_to_string(&path).await.unwrap(),
        "alpha\r\nnew\r\nbeta\r\n"
    );
}

/// The third file of a patch didn't fit, and the first two were changed already
/// (found while reading, 2026-12-30).
#[tokio::test]
async fn a_patch_that_fits_nowhere_changes_nothing_and_says_all_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str| dir.path().join(name);
    for (name, text) in [("a.txt", "one\ntwo\nthree\n"), ("b.txt", "four\nfive\n")] {
        std::fs::write(file(name), text).unwrap();
    }
    let patch = |second: &str| {
        format!(
            "*** Begin Patch\n*** Add File: new/c.txt\n+c\n*** Update File: a.txt\n@@\n one\n-two\n+2\n*** Update \
             File: b.txt\n@@\n-{second}\n+5\n*** End Patch"
        )
    };
    let run = async |patch: String| {
        let ctx = ctx(dir.path());
        let out = ApplyPatchTool.execute(json!({ "patch": patch }), &ctx);
        out.await.unwrap()
    };
    let wrong = run(patch("fife")).await;
    assert!(
        wrong.contains("nothing was changed") && wrong.contains("b.txt hunk 1"),
        "{wrong}"
    );
    assert_eq!(
        std::fs::read_to_string(file("a.txt")).unwrap(),
        "one\ntwo\nthree\n"
    );
    assert!(!file("new").exists());

    let right: Value = serde_json::from_str(&run(patch("five")).await).unwrap();
    assert_eq!(std::fs::read_to_string(file("b.txt")).unwrap(), "four\n5\n");
    assert_eq!(std::fs::read_to_string(file("new/c.txt")).unwrap(), "c");
    assert_eq!(
        right["now"]["a.txt"],
        "1: one\n2: (your text)\n3: three\n4: "
    );
}

#[tokio::test]
async fn a_patch_may_come_back_to_a_file_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let patch = "*** Begin Patch\n*** Add File: a.txt\n+one\n+two\n*** Update File: a.txt\n@@\n one\n-two\n+2\n*** End Patch";
    let ctx = ctx(dir.path());
    let out = ApplyPatchTool.execute(json!({ "patch": patch }), &ctx);
    let out = out.await.unwrap();
    assert!(out.contains("\"ok\":true"), "{out}");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "one\n2"
    );
}
