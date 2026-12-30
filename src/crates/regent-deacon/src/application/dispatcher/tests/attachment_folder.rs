//! A pasted or dropped folder arrives as one bundle and is staged with its
//! layout, so the agent reads `proj/src/a.php` where the owner had it.
use super::{attachment_line, unpack_folder};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

fn bundle(files: &[(&str, &[u8])]) -> Vec<u8> {
    let files: Vec<_> = files
        .iter()
        .map(|(path, data)| json!({"path": path, "data_base64": STANDARD.encode(data)}))
        .collect();
    serde_json::to_vec(&json!({ "files": files })).unwrap()
}

#[test]
fn a_folder_bundle_is_staged_with_its_layout() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("k3-proj");
    let staged = unpack_folder(
        &dest,
        &bundle(&[("index.php", b"<?php echo 1;"), ("src/lib/a.php", b"<?php")]),
    )
    .unwrap();
    assert_eq!(staged, 2);
    assert_eq!(
        std::fs::read(dest.join("index.php")).unwrap(),
        b"<?php echo 1;"
    );
    assert_eq!(
        std::fs::read(dest.join("src").join("lib").join("a.php")).unwrap(),
        b"<?php"
    );
}

#[test]
fn a_bundle_cannot_write_outside_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("k3-proj");
    for bad in [
        "../evil.txt",
        "a/../../evil.txt",
        "C:/evil.txt",
        "a\\b.txt",
        "",
        "a//b",
    ] {
        assert!(
            unpack_folder(&dest, &bundle(&[(bad, b"x")])).is_err(),
            "should refuse {bad:?}"
        );
    }
    assert!(!dir.path().join("evil.txt").exists());
    // Every path is checked before anything is written.
    assert!(unpack_folder(&dest, &bundle(&[("ok.txt", b"x"), ("../evil.txt", b"x")])).is_err());
    assert!(!dest.join("ok.txt").exists());
    // Not a bundle at all, or an empty one: refused, nothing written.
    assert!(unpack_folder(&dest, b"not json").is_err());
    assert!(unpack_folder(&dest, &bundle(&[])).is_err());
}

#[test]
fn the_turn_names_a_staged_folder_as_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.pdf");
    std::fs::write(&file, b"%PDF").unwrap();
    let (file, folder) = (file.display().to_string(), dir.path().display().to_string());
    assert_eq!(
        attachment_line(&file),
        format!("\n\n[attached file: {file}]")
    );
    assert_eq!(
        attachment_line(&folder),
        format!("\n\n[attached folder: {folder}]")
    );
}

#[test]
fn a_folder_upload_never_merges_with_an_earlier_copy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project");
    unpack_folder(&path, &bundle(&[("original", b"one")])).unwrap();
    assert!(unpack_folder(&path, &bundle(&[("original", b"two")])).is_err());
    assert_eq!(std::fs::read(path.join("original")).unwrap(), b"one");
}

#[test]
fn the_engine_enforces_the_folder_limits_and_rejects_ambiguous_names() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project");
    let rows: Vec<_> = (0..201).map(|i| format!("file{i}")).collect();
    let entries: Vec<_> = rows.iter().map(|s| (s.as_str(), &b""[..])).collect();
    assert!(unpack_folder(&path, &bundle(&entries)).is_err());
    assert!(unpack_folder(&path, &bundle(&[("x", b"1"), ("x", b"2")])).is_err());
    assert!(unpack_folder(&path, &bundle(&[("dir/a", b"1"), ("dir", b"2")])).is_err());
    assert!(!path.exists());
}

#[test]
fn a_retry_preserves_both_uploads_and_their_original_names() {
    let dir = tempfile::tempdir().unwrap();
    for folder in [false, true] {
        let name = if folder { "project" } else { "notes.txt" };
        let put = |data: &[u8]| {
            let bytes = if folder {
                bundle(&[("file", data)])
            } else {
                data.to_vec()
            };
            let path = super::stage(dir.path(), name, folder, &bytes).unwrap();
            assert_eq!(path.file_name().unwrap(), name);
            if folder { path.join("file") } else { path }
        };
        let a = put(b"first");
        let b = put(b"second");
        assert_ne!(a, b);
        assert_eq!(std::fs::read(a).unwrap(), b"first");
        assert_eq!(std::fs::read(b).unwrap(), b"second");
    }
}
