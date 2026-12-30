use super::remove_tree;

/// A program that is just ending still holds its own file.
#[test]
fn a_folder_goes_as_soon_as_its_program_has_ended() {
    let base = std::env::temp_dir().join(format!("regent-ending-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let program = base.join("regent-deacon.exe");
    std::fs::copy(crate::launch::windows_program("ping.exe"), &program).unwrap();
    let mut running = std::process::Command::new(&program)
        .args(["-n", "3", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let gone = remove_tree(&base);
    running.wait().unwrap();
    let _ = std::fs::remove_dir_all(&base);
    assert!(gone.is_ok(), "{gone:?}");
}
