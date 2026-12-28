//! Two writes to one project at once (critic I3): a new slug is claimed by
//! creating its folder, and one call at a time holds a project from its write
//! through its poster to any rollback.

use super::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Barrier};

const MOTION: &str = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":2}"#;

#[test]
fn parallel_creates_with_one_title_get_their_own_slugs() {
    let home = tempfile::tempdir().unwrap();
    let store = Arc::new(home.path().join("create"));
    let start = Arc::new(Barrier::new(4));
    let calls: Vec<_> = (0..4)
        .map(|i| {
            let (store, start) = (Arc::clone(&store), Arc::clone(&start));
            std::thread::spawn(move || {
                start.wait();
                let page = format!("<p>call {i}</p>");
                let (project, held) =
                    write_held(&store, None, "Launch film", &page, MOTION, &[]).unwrap();
                (i, project, held)
            })
        })
        .collect();
    let mut made: Vec<_> = calls.into_iter().map(|c| c.join().unwrap()).collect();
    let mut slugs: Vec<&str> = made.iter().map(|(_, p, _)| p.slug.as_str()).collect();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), 4, "{slugs:?}");
    for (i, project, _) in &made {
        let page = std::fs::read_to_string(project.dir.join("index.html")).unwrap();
        assert_eq!(page, format!("<p>call {i}</p>"), "{}", project.slug);
    }
    // One poster fails: only that new project goes, under its own hold.
    let (_, failed, held) = made.pop().unwrap();
    discard_last_write(&store, &failed.slug).unwrap();
    drop(held);
    assert!(!failed.dir.exists());
    assert!(
        made.iter()
            .all(|(_, p, _)| p.dir.join("index.html").is_file())
    );
}

#[test]
fn a_held_project_refuses_another_write_or_restore_until_it_is_let_go() {
    let home = tempfile::tempdir().unwrap();
    let store = home.path();
    write(store, Some("a"), "A", "<p>one</p>", MOTION, &[]).unwrap();
    let (_, held) = write_held(store, Some("a"), "A", "<p>two</p>", MOTION, &[]).unwrap();
    let busy = |r: Result<Project, MediaError>| r.unwrap_err().to_string();
    assert!(busy(write(store, Some("a"), "A", "<p>3</p>", MOTION, &[])).contains("busy"));
    assert!(busy(restore(store, "a", 1)).contains("busy"));
    // Another project, and the same name in another store, are not held.
    assert!(write(store, Some("b"), "B", "<p>b</p>", MOTION, &[]).is_ok());
    let chat = home.path().join("chat");
    assert!(write(&chat, Some("a"), "A", "<p>c</p>", MOTION, &[]).is_ok());
    drop(held);
    assert!(restore(store, "a", 1).is_ok());
    let detail = get(store, "a").unwrap();
    assert_eq!((detail.version, detail.versions), (3, vec![1, 2]));
}

#[test]
fn windows_device_names_are_never_slugs() {
    for name in ["con", "prn", "aux", "nul", "com1", "com9", "lpt1", "lpt9"] {
        assert!(!crate::domain::slug::is_valid(name), "{name}");
        assert_eq!(
            slug_for(&name.to_uppercase(), &BTreeSet::new()),
            format!("{name}-2")
        );
    }
    for fine in ["com", "com10", "console", "nul-2", "lpt"] {
        assert!(crate::domain::slug::is_valid(fine), "{fine}");
    }
    let home = tempfile::tempdir().unwrap();
    let made = write(home.path(), None, "CON", "<p>x</p>", MOTION, &[]).unwrap();
    assert_eq!(made.slug, "con-2");
    assert!(write(home.path(), Some("nul"), "N", "<p>x</p>", MOTION, &[]).is_err());
}

/// After critic M4 (reads): a project folder that is a link or junction is
/// never written through either, so an edit cannot land files where it points.
#[test]
fn a_project_folder_that_is_a_link_is_never_written_through() {
    let home = tempfile::tempdir().unwrap();
    let store = home.path().join("create");
    let outside = home.path().join("outside");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let link_dir = crate::application::export_project::tests::link_dir;
    if !link_dir(&store.join("leak"), &outside) {
        eprintln!("skipped: this machine cannot make symbolic links or junctions");
        return;
    }
    let asset = vec![("assets/a.txt".to_owned(), b"x".to_vec())];
    let wrote = write(&store, Some("leak"), "Leak", "<p>x</p>", MOTION, &asset);
    assert!(wrote.is_err(), "wrote through a link");
    assert!(std::fs::read_dir(&outside).unwrap().next().is_none());
    assert!(restore(&store, "leak", 1).is_err());
}

/// Critic M4: a delete takes the project's hold, so it never runs under a
/// write that would make the folder again as a ghost.
#[test]
fn a_delete_waits_for_a_held_project() {
    let home = tempfile::tempdir().unwrap();
    let store = home.path();
    let (project, held) = write_held(store, None, "Film", "<p>x</p>", MOTION, &[]).unwrap();
    let busy = delete(store, &project.slug).unwrap_err().to_string();
    assert!(busy.contains("busy"), "{busy}");
    assert!(project.dir.join("index.html").is_file());
    drop(held);
    delete(store, &project.slug).unwrap();
    assert!(!project.dir.exists());
}

/// Critic M5: a first write that fails after its slug is claimed gives the
/// folder back, so the name is free again.
#[test]
fn a_failed_first_write_leaves_no_folder_behind() {
    let home = tempfile::tempdir().unwrap();
    let store = home.path();
    let clash = vec![
        ("assets/a.png".to_owned(), vec![1]),
        ("assets/a.png/b.png".to_owned(), vec![2]),
    ];
    assert!(write(store, None, "Film", "<p>x</p>", MOTION, &clash).is_err());
    assert!(write(store, Some("named"), "N", "<p>x</p>", MOTION, &clash).is_err());
    assert!(
        std::fs::read_dir(store).unwrap().next().is_none(),
        "a folder stayed"
    );
    let made = write(store, None, "Film", "<p>x</p>", MOTION, &[]).unwrap();
    assert_eq!(made.slug, "film");
}
