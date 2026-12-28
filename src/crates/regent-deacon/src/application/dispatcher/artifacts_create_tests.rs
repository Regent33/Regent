//! Unit tests for `artifacts_create`: Create projects in the Artifacts window.

use super::super::artifacts_ops::{delete_artifact, get_artifact, list_artifacts};

#[test]
fn create_projects_list_as_their_own_artifact_groups() {
    let root = tempfile::tempdir().unwrap();
    let project = |slug: &str| root.path().join("create").join(slug);
    for slug in ["logo-sting", "pricing"] {
        std::fs::create_dir_all(project(slug).join("exports")).unwrap();
        std::fs::create_dir_all(project(slug).join("kit")).unwrap();
        std::fs::write(project(slug).join("index.html"), b"<p>x</p>").unwrap();
        std::fs::write(project(slug).join("composition.json"), b"{}").unwrap();
        std::fs::write(project(slug).join("kit/regent.css"), b"x").unwrap();
    }
    std::fs::write(project("logo-sting").join("exports/clip.mp4"), b"v").unwrap();
    // A PNG export is a folder of screens (M8).
    std::fs::create_dir_all(project("logo-sting").join("exports/shots")).unwrap();
    std::fs::write(project("logo-sting").join("exports/shots/Home.png"), b"p").unwrap();
    std::fs::create_dir_all(root.path().join("notes")).unwrap();
    std::fs::write(root.path().join("notes/a.md"), b"hi").unwrap();
    // A folder with no composition.json (a ghost an export left, M9) is no project.
    std::fs::create_dir_all(project("ghost").join("exports")).unwrap();

    let list = list_artifacts(root.path());
    let groups = list.as_array().unwrap();
    let names: Vec<&str> = groups.iter().map(|g| g["name"].as_str().unwrap()).collect();
    assert!(
        names.contains(&"create/logo-sting") && names.contains(&"create/pricing"),
        "{names:?}"
    );
    assert!(!names.contains(&"create/ghost"), "{names:?}");
    assert!(
        names.contains(&"notes") && !names.contains(&"create"),
        "{names:?}"
    );

    let group = groups
        .iter()
        .find(|g| g["name"] == "create/logo-sting")
        .unwrap();
    let files: Vec<(&str, &str)> = group["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["name"].as_str().unwrap(), f["rel"].as_str().unwrap()))
        .collect();
    assert!(
        files.contains(&("index.html", "create/logo-sting/index.html")),
        "{files:?}"
    );
    assert!(
        files.contains(&("exports/clip.mp4", "create/logo-sting/exports/clip.mp4")),
        "{files:?}"
    );
    let shot = (
        "exports/shots/Home.png",
        "create/logo-sting/exports/shots/Home.png",
    );
    assert!(files.contains(&shot), "{files:?}");
    assert!(
        files.iter().all(|(n, _)| !n.contains("regent.css")),
        "the kit is not an artifact"
    );
    // The window opens them through the same two calls as any artifact.
    assert!(get_artifact(root.path(), "create/logo-sting/index.html").is_ok());
    // One whole project goes like any run; a folder inside it does not.
    assert!(delete_artifact(root.path(), "create/logo-sting/exports").is_err());
    assert!(delete_artifact(root.path(), "create/logo-sting").is_ok());
    assert!(!project("logo-sting").exists() && project("pricing").exists());
}

/// Critic I1: chat-platform sessions write in `artifacts/chat`. The owner
/// still sees what they made: `chat/<run>` and `chat/create/<slug>` groups.
#[test]
fn chat_artifacts_list_as_their_own_groups() {
    let root = tempfile::tempdir().unwrap();
    let chat = root.path().join("chat");
    let pitch = chat.join("create/pitch");
    std::fs::create_dir_all(&pitch).unwrap();
    std::fs::write(pitch.join("index.html"), b"<p>x</p>").unwrap();
    std::fs::write(pitch.join("composition.json"), b"{}").unwrap();
    std::fs::create_dir_all(chat.join("report")).unwrap();
    std::fs::write(chat.join("report/a.pdf"), b"%PDF").unwrap();

    let list = list_artifacts(root.path());
    let groups = list.as_array().unwrap();
    let names: Vec<&str> = groups.iter().map(|g| g["name"].as_str().unwrap()).collect();
    assert!(
        names.contains(&"chat/create/pitch") && names.contains(&"chat/report"),
        "{names:?}"
    );
    assert!(
        !names.contains(&"chat") && !names.contains(&"chat/create"),
        "{names:?}"
    );
    let group = groups
        .iter()
        .find(|g| g["name"] == "chat/create/pitch")
        .unwrap();
    assert_eq!(
        group["files"][0]["rel"],
        "chat/create/pitch/composition.json"
    );
    assert!(get_artifact(root.path(), "chat/report/a.pdf").is_ok());
    // A whole chat project or run goes; the chat area and its store never do.
    for rel in ["chat", "chat/create", "chat/create/.."] {
        assert!(delete_artifact(root.path(), rel).is_err(), "{rel}");
    }
    assert!(delete_artifact(root.path(), "chat/create/pitch").is_ok());
    assert!(delete_artifact(root.path(), "chat/report").is_ok());
    assert!(chat.join("create").exists() && !pitch.exists());
}

/// A folder delete is judged by where it resolves, not by its words:
/// `create/..`, `.` and an empty path name the artifacts root itself, and
/// `create` or `create/.` the whole project store.
#[test]
fn a_delete_never_reaches_the_root_or_the_whole_store() {
    let root = tempfile::tempdir().unwrap();
    let keep = root.path().join("create").join("pricing");
    std::fs::create_dir_all(&keep).unwrap();
    std::fs::create_dir_all(root.path().join("notes")).unwrap();
    for rel in [
        "create/..",
        "create\\..",
        "create/.",
        ".",
        "",
        "create",
        "create/pricing/..",
    ] {
        assert!(
            delete_artifact(root.path(), rel).is_err(),
            "{rel:?} must be refused"
        );
        assert!(keep.exists(), "{rel:?} deleted a project");
    }
    assert!(root.path().join("notes").exists());
}

/// Critic M4: deleting a project takes its hold, so it never runs beneath a
/// `create_project` write that would make the folder again as a ghost.
#[test]
fn a_project_delete_waits_for_a_write_in_flight() {
    use regent_media::application::project::write_held;
    let root = tempfile::tempdir().unwrap();
    let motion = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":2}"#;
    for store in ["create", "chat/create"] {
        let store = root.path().join(store);
        let (project, held) = write_held(&store, None, "Film", "<p>x</p>", motion, &[]).unwrap();
        let rel = project
            .dir
            .strip_prefix(root.path())
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let busy = delete_artifact(root.path(), &rel).unwrap_err();
        assert!(busy.contains("busy"), "{busy}");
        assert!(project.dir.join("index.html").is_file());
        drop(held);
        assert!(delete_artifact(root.path(), &rel).is_ok());
        assert!(!project.dir.exists());
    }
}
