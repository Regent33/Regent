use super::*;
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "regent-drop-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn arbitrary_paths_and_replayed_grants_cannot_read_files() {
    let temp = Fixture::new();
    let selected = temp.file("selected.pdf", b"selected");
    let secret = temp.file("secret.txt", b"private");
    let now = Instant::now();
    let mut grants = DropGrants::default();
    grants.record(std::slice::from_ref(&selected), now);
    assert!(grants.take(&secret, now).is_err());
    assert_eq!(
        read_bounded(grants.take(&selected, now).unwrap()).unwrap(),
        b"selected"
    );
    assert!(grants.take(&selected, now).is_err());
}

#[test]
fn all_extensions_and_empty_files_preserve_bytes() {
    let temp = Fixture::new();
    let now = Instant::now();
    let mut grants = DropGrants::default();
    for name in [
        "image.png",
        "report.pdf",
        "data.zip",
        "program.exe",
        "custom.xyz",
        "README",
    ] {
        let path = temp.file(name, &[0, 255, 10, 42]);
        grants.record(std::slice::from_ref(&path), now);
        assert_eq!(
            read_bounded(grants.take(&path, now).unwrap()).unwrap(),
            [0, 255, 10, 42]
        );
    }
    let path = temp.file("empty.txt", &[]);
    grants.record(std::slice::from_ref(&path), now);
    assert!(read_bounded(grants.take(&path, now).unwrap())
        .unwrap()
        .is_empty());
}

#[test]
fn expired_grants_and_directories_are_rejected() {
    let temp = Fixture::new();
    let path = temp.file("file.txt", b"x");
    let now = Instant::now();
    let mut grants = DropGrants::default();
    grants.record(&[path.clone(), temp.0.clone()], now);
    assert!(grants.take(&temp.0, now).is_err());
    assert!(grants.take(&path, now + GRANT_LIFETIME).is_err());
}

#[test]
fn oversized_files_are_rejected_before_read_and_if_they_grow_after_drop() {
    let temp = Fixture::new();
    let path = temp.file("large.bin", b"x");
    let now = Instant::now();
    let mut grants = DropGrants::default();
    grants.record(std::slice::from_ref(&path), now);
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(MAX_FILE_BYTES + 1)
        .unwrap();
    assert!(read_bounded(grants.take(&path, now).unwrap()).is_err());
    grants.record(std::slice::from_ref(&path), now);
    assert!(grants.take(&path, now).is_err());
}

#[test]
fn a_missing_file_does_not_discard_the_rest_of_a_drop() {
    let temp = Fixture::new();
    let good = temp.file("good.txt", b"ok");
    let missing = temp.0.join("missing.txt");
    let now = Instant::now();
    let mut grants = DropGrants::default();
    grants.record(&[missing.clone(), good.clone()], now);
    assert!(grants.take(&missing, now).is_err());
    assert_eq!(
        read_bounded(grants.take(&good, now).unwrap()).unwrap(),
        b"ok"
    );
}
