use super::*;
use std::time::SystemTime;

#[test]
fn a_fresh_marker_means_sharing_and_a_stale_or_missing_one_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("screen-share.on");
    assert!(!screen_shared(&marker), "no marker");
    std::fs::write(&marker, "").unwrap();
    assert!(screen_shared(&marker), "just touched");
    let stale = SystemTime::now() - Duration::from_secs(30);
    std::fs::File::options()
        .write(true)
        .open(&marker)
        .unwrap()
        .set_modified(stale)
        .unwrap();
    assert!(!screen_shared(&marker), "30 s old");
}
