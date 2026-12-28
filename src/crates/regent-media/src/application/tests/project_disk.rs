//! Critic I2: a version shares the asset bytes it did not change, an edited
//! asset never reaches back into an old version, and one project, every
//! version included, stays under its size cap.

use super::*;
use std::fs;

const MOTION: &str = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":2}"#;
const MB: usize = 1024 * 1024;

fn save(root: &Path, html: &str, assets: &[(&str, Vec<u8>)]) -> Result<Project, MediaError> {
    let assets: Vec<(String, Vec<u8>)> = assets
        .iter()
        .map(|(p, b)| ((*p).to_owned(), b.clone()))
        .collect();
    write(root, Some("film"), "Film", html, MOTION, &assets)
}

#[test]
fn a_version_shares_the_asset_bytes_it_did_not_change() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let p = save(root, "<p>one</p>", &[("assets/bg.mp4", vec![1; MB])]).unwrap();
    for n in 2..=4 {
        save(root, &format!("<p>{n}</p>"), &[]).unwrap();
    }
    for n in 1..=3 {
        let old = p.dir.join(format!("versions/{n}/assets/bg.mp4"));
        assert!(
            same_file::is_same_file(&old, p.dir.join("assets/bg.mp4")).unwrap(),
            "version {n} holds its own copy"
        );
    }
}

#[test]
fn an_edited_asset_keeps_the_old_bytes_in_the_old_version() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let p = save(root, "<p>one</p>", &[("assets/bg.mp4", vec![1; MB])]).unwrap();
    save(root, "<p>two</p>", &[("assets/bg.mp4", vec![2; MB])]).unwrap();
    restore(root, "film", 1).unwrap();
    save(root, "<p>four</p>", &[("assets/bg.mp4", vec![4; MB])]).unwrap();
    let first = |n: u32| fs::read(p.dir.join(format!("versions/{n}/assets/bg.mp4"))).unwrap()[0];
    assert_eq!((first(1), first(2), first(3)), (1, 2, 1));
    assert_eq!(fs::read(p.dir.join("assets/bg.mp4")).unwrap()[0], 4);
}

/// The latest write's timeline check reaches the page through `get`, and only
/// for the version it checked: a newer write or a restore was never checked.
#[test]
fn timeline_warnings_belong_to_the_version_they_checked() {
    use crate::application::project_list::save_checks;
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let p = save(root, "<p>one</p>", &[]).unwrap();
    let warned = |root: &Path| get(root, "film").unwrap().warnings;
    assert!(warned(root).is_empty(), "nothing checked yet");
    save_checks(&p.dir, &["nothing changes after 1 s".to_owned()]).unwrap();
    assert_eq!(warned(root), ["nothing changes after 1 s"]);
    save(root, "<p>two</p>", &[]).unwrap();
    assert!(warned(root).is_empty(), "version 2 was never checked");
    save_checks(&p.dir, &["one-shot".to_owned()]).unwrap();
    restore(root, "film", 1).unwrap();
    assert!(warned(root).is_empty(), "a restore is a version of its own");
}

/// The page's preview plays the soundtrack, so a project's detail carries it,
/// with the field names composition.json uses.
#[test]
fn the_detail_carries_the_soundtrack() {
    let home = tempfile::tempdir().unwrap();
    let comp = r#"{"kind":"motion","width":64,"height":48,"fps":10,"duration_s":2,
        "audio":[{"file":"assets/bed.mp3","loop":true,"start_s":1}]}"#;
    write(home.path(), Some("film"), "Film", "<p>x</p>", comp, &[]).unwrap();
    let detail = serde_json::to_value(get(home.path(), "film").unwrap()).unwrap();
    let bed = &detail["audio"][0];
    assert_eq!(
        (bed["file"].as_str(), bed["loop"].as_bool()),
        (Some("assets/bed.mp3"), Some(true))
    );
    assert_eq!(bed["start_s"], 1.0);
}

/// The cap counts the whole project on disk. A file stretched to its length
/// without writing it stands in for a long history of big edits.
#[test]
fn a_write_past_the_project_cap_is_refused_in_plain_words() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let p = save(root, "<p>one</p>", &[]).unwrap();
    fs::create_dir_all(p.dir.join("versions/1/assets")).unwrap();
    let filler = fs::File::create(p.dir.join("versions/1/assets/old.mp4")).unwrap();
    filler.set_len(4095 * MB as u64).unwrap();
    drop(filler);
    let refused = save(root, "<p>two</p>", &[("assets/new.mp4", vec![0; 2 * MB])]);
    let message = refused.map(|_| ()).unwrap_err().to_string();
    assert!(message.contains("4 GB"), "{message}");
    assert!(!p.dir.join("assets/new.mp4").exists(), "nothing written");
    fs::remove_file(p.dir.join("versions/1/assets/old.mp4")).unwrap();
    assert!(save(root, "<p>two</p>", &[("assets/new.mp4", vec![0; 2 * MB])]).is_ok());
}
