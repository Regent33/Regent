//! What stays readable beside closed paths, on every OS.

use super::*;
use std::collections::BTreeSet;

fn made(dir: &Path, files: &[&str]) {
    for file in files {
        let at = dir.join(file);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, "x").unwrap();
    }
}

#[test]
fn what_lies_beside_the_way_to_a_key_stays_readable_and_nothing_new_does() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    made(
        top,
        &[
            "etc/passwd",
            "home/u/.netrc",
            "home/u/notes.txt",
            "home/u/.ssh/id",
            "home/u/.config/gh/hosts.yml",
            "home/u/.config/fish/config.fish",
            "home/u/.regent/.env",
            "home/u/.regent/ws/main.rs",
            "home/u/work/a/b.txt",
        ],
    );
    let home = top.join("home/u");
    let closed = [
        ".netrc",
        ".ssh",
        ".config/gh",
        ".regent",
        ".npmrc",
        "work/a/key",
    ];
    let closed = closed.map(|name| home.join(name));
    let open = [home.join(".regent/ws"), home.join("work")];
    let found = beside(top, &closed, &open);
    let names: BTreeSet<String> = (found.iter())
        .map(|p| p.strip_prefix(top).unwrap())
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    // No folder on the way is among them: what appears there later, a first
    // `.npmrc` or a new `.netrc`, can't be read.
    let want = [
        "etc",
        "home/u/.config/fish",
        "home/u/.regent/ws",
        "home/u/notes.txt",
        // A project is open whole: what a command makes in it, it reads.
        "home/u/work",
    ];
    assert_eq!(names, want.map(String::from).into());
}
