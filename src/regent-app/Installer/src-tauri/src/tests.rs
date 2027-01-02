use super::*;

#[test]
fn check_location_leaves_no_litter() {
    // The bug this pins: probing D:\Program Files\Regent then backing out
    // stranded an empty directory that needed administrator to delete.
    let base = std::env::temp_dir().join(format!("regent-loc-{}", std::process::id()));
    let target = base.join("a").join("b");
    assert!(check_location(target.display().to_string()).is_ok());
    assert!(
        !base.exists(),
        "probe left {base:?} behind — the created chain must be unwound"
    );

    // A directory that already existed is not ours to remove.
    std::fs::create_dir_all(&base).unwrap();
    assert!(check_location(base.display().to_string()).is_ok());
    assert!(base.exists(), "pre-existing target must survive the probe");

    // One with somebody's files in it is never his: removing him removes it.
    std::fs::write(base.join("thesis.docx"), "").unwrap();
    let refused = check_location(base.display().to_string()).unwrap_err();
    assert!(refused.contains("other files"), "{refused}");
    // An install that already sits in such a folder can still be updated.
    let bin = base.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let engine = format!("regent-deacon{}", std::env::consts::EXE_SUFFIX);
    std::fs::write(bin.join(engine), "").unwrap();
    assert!(check_location(base.display().to_string()).is_ok());
    assert!(uninstall::holds_other_files(&base));
    std::fs::remove_dir_all(&bin).unwrap();
    std::fs::remove_file(base.join("thesis.docx")).unwrap();
    assert!(!uninstall::holds_other_files(&base));

    // A `bin` of programs that aren't his is somebody's own folder too.
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("my-tool.exe"), "").unwrap();
    assert!(check_location(base.display().to_string()).is_err());
    // One that a setup left half done isn't.
    std::fs::write(bin.join("Regent-cli.exe"), "").unwrap();
    assert!(check_location(base.display().to_string()).is_ok());
    std::fs::remove_dir_all(&base).unwrap();
}
