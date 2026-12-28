use super::*;

#[test]
fn a_download_that_is_not_the_measured_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("model");
    std::fs::write(&file, b"abc").unwrap();
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert!(verify(&file, abc).is_ok());
    std::fs::write(&file, b"abd").unwrap();
    assert!(verify(&file, abc).unwrap_err().contains("checksum"));
}

#[test]
fn a_model_already_here_needs_no_download() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(parakeet_dir(dir.path())).unwrap();
    assert_eq!(ensure_parakeet(dir.path()), Ok(parakeet_dir(dir.path())));
}
