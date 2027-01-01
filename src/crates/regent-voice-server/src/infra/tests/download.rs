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

/// Another file took Parakeet's place on 2026-12-25, and every start fetched
/// its 500 MB to throw them away.
#[test]
fn a_replaced_file_is_refused_before_it_is_fetched() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/model.tar.bz2", server.local_addr().unwrap());
    let served = std::thread::spawn(move || {
        let (mut them, _) = server.accept().unwrap();
        let _ = them.read(&mut [0; 4096]);
        let head = b"HTTP/1.1 200 OK\r\ncontent-length: 500000000\r\n\r\n";
        std::io::Write::write_all(&mut them, head).unwrap();
    });
    let dir = tempfile::tempdir().unwrap();
    let why = fetch_and_unpack(&url, Some((3, "")), dir.path(), "model", &|_| {}).unwrap_err();
    served.join().unwrap();
    assert!(why.contains("replaced the file (500000000 bytes"), "{why}");
}

#[test]
fn a_model_already_here_needs_no_download() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(parakeet_dir(dir.path())).unwrap();
    assert_eq!(ensure_parakeet(dir.path()), Ok(parakeet_dir(dir.path())));
}
