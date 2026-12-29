//! Names and places of staged files.

use super::{attachment_within_root, sanitize_component};

#[test]
fn sanitize_rejects_traversal_and_separators() {
    // Rejected: traversal, nesting, absolute/drive, dot names, empties.
    for bad in [
        "",
        "   ",
        ".",
        "..",
        "../x",
        "a/b",
        "a\\b",
        "..\\evil",
        "C:\\x",
        "x:stream",
        "foo/../bar",
        "a\0b",
    ] {
        assert!(sanitize_component(bad).is_none(), "should reject {bad:?}");
    }
    // Accepted: plain names (trimmed).
    assert_eq!(
        sanitize_component("report.pdf").as_deref(),
        Some("report.pdf")
    );
    assert_eq!(sanitize_component("  a.txt ").as_deref(), Some("a.txt"));
    assert_eq!(
        sanitize_component("photo 2026.png").as_deref(),
        Some("photo 2026.png")
    );
}

#[test]
fn within_root_gates_by_real_location() {
    let root = tempfile::tempdir().unwrap();
    let inside = root.path().join("s1");
    std::fs::create_dir_all(&inside).unwrap();
    let file = inside.join("a.txt");
    std::fs::write(&file, b"hi").unwrap();
    assert!(attachment_within_root(root.path(), &file));

    // A sibling directory outside the root is rejected.
    let outside = tempfile::tempdir().unwrap();
    let other = outside.path().join("b.txt");
    std::fs::write(&other, b"no").unwrap();
    assert!(!attachment_within_root(root.path(), &other));

    // A non-existent path can't be proven inside → rejected.
    assert!(!attachment_within_root(
        root.path(),
        &inside.join("ghost.txt")
    ));
}

/// Windows takes seconds to find out that a computer isn't there: so this
/// one was never asked for.
#[test]
fn a_path_on_another_computer_is_refused_unseen() {
    let root = tempfile::tempdir().unwrap();
    let started = std::time::Instant::now();
    for theirs in [
        r"\\regent-test.invalid\share\pin-4711.png",
        "//regent-test.invalid/share/pin-4711.png",
        r"\\?\UNC\regent-test.invalid\share\pin-4711.png",
    ] {
        assert!(!attachment_within_root(
            root.path(),
            &root.path().join(theirs)
        ));
    }
    assert!(
        started.elapsed().as_millis() < 500,
        "{:?}",
        started.elapsed()
    );
}
