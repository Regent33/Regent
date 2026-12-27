use super::super::project::{delete, list, list_all, set_archived, write};
use super::super::project_lock::hold;
use std::path::Path;

fn make(store: &Path, name: &str) {
    let composition = r#"{"kind":"mockup","width":640,"height":360}"#;
    write(
        store,
        Some(name),
        name,
        "<section data-screen=\"A\">test</section>",
        composition,
        &[],
    )
    .unwrap();
}

#[test]
fn archive_is_reversible_and_delete_is_scoped_to_one_valid_project() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("create");
    make(&root, "first");
    make(&root, "other");
    let page = root.join("first/index.html");
    let bytes = std::fs::read(&page).unwrap();
    set_archived(&root, "first", true).unwrap();
    assert_eq!(list(&root).len(), 1);
    assert!(
        list_all(&root)
            .iter()
            .any(|p| p.slug == "first" && p.archived)
    );
    set_archived(&root, "first", false).unwrap();
    assert_eq!(list(&root).len(), 2);
    assert_eq!(bytes, std::fs::read(&page).unwrap());
    let held = hold(&root.join("first")).unwrap();
    assert!(set_archived(&root, "first", true).is_err());
    assert!(delete(&root, "first").is_err());
    drop(held);
    assert!(set_archived(&root, "../other", true).is_err());
    assert!(delete(&root, "../create/other").is_err());
    delete(&root, "first").unwrap();
    assert!(!page.exists());
    assert!(root.join("other/index.html").is_file());
}
