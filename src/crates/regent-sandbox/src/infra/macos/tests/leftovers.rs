use super::*;
use std::cell::RefCell;

fn running(home: &Path, temp: &Path) -> Running {
    Running::begin(home, temp).unwrap()
}

fn notes_in(home: &Path) -> usize {
    fs::read_dir(notes(home)).map_or(0, Iterator::count)
}

#[test]
fn a_sandbox_that_ends_takes_its_temp_folder_and_its_note_along() {
    let dir = tempfile::tempdir().unwrap();
    let temp = dir.path().join("t").join("one");
    let sandbox = running(dir.path(), &temp);
    assert!(temp.is_dir(), "it makes the folder");
    assert_eq!(notes_in(dir.path()), 1);
    fs::create_dir_all(temp.join("go/mod/x")).unwrap();
    fs::write(temp.join("go/mod/x/file"), "x").unwrap();
    drop(sandbox);
    assert!(!temp.exists());
    assert_eq!(notes_in(dir.path()), 0);
    assert!(temp.parent().unwrap().is_dir());
}

#[test]
fn only_the_dead_are_swept() {
    let dir = tempfile::tempdir().unwrap();
    let (living, dead) = (dir.path().join("living"), dir.path().join("dead"));
    let sandbox = running(dir.path(), &living);
    // As a killed Regent leaves it: a note, and nobody who holds its lock.
    fs::create_dir(&dead).unwrap();
    let text = dead.to_str().unwrap();
    fs::write(notes(dir.path()).join("regent.sandbox.9.9.9"), text).unwrap();
    // One that isn't named yet, and a file of somebody else's.
    fs::write(notes(dir.path()).join(".regent.sandbox.8.8.8"), text).unwrap();
    fs::write(notes(dir.path()).join("readme.txt"), text).unwrap();
    let ended = RefCell::new(Vec::new());
    let swept = sweep(dir.path(), |mark| ended.borrow_mut().push(mark.to_owned()));
    assert_eq!(
        (swept, ended.into_inner()),
        (1, vec!["regent.sandbox.9.9.9".to_owned()])
    );
    assert!(living.is_dir() && !dead.exists());
    assert_eq!(notes_in(dir.path()), 3);
    drop(sandbox);
    assert_eq!(sweep(dir.path(), |_| panic!("nobody is left")), 0);
}

#[test]
fn no_two_sandboxes_have_the_same_mark() {
    let dir = tempfile::tempdir().unwrap();
    let (one, two) = (running(dir.path(), dir.path()), dir.path().join("two"));
    assert_ne!(one.mark, running(dir.path(), &two).mark);
}

#[cfg(unix)]
#[test]
fn what_is_read_only_goes_too_and_what_a_link_leads_to_stays() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = tempfile::tempdir().unwrap();
    let (temp, theirs) = (dir.path().join("t"), dir.path().join("theirs"));
    fs::create_dir(&theirs).unwrap();
    let read_only = |path: &Path| {
        fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
    };
    read_only(&theirs);
    let sandbox = running(dir.path(), &temp);
    let module = temp.join("go/pkg/mod/x@v1");
    fs::create_dir_all(&module).unwrap();
    fs::write(module.join("x.go"), "package x").unwrap();
    symlink(&theirs, module.join("out")).unwrap();
    read_only(&module);
    read_only(module.parent().unwrap());
    drop(sandbox);
    assert!(!temp.exists());
    let mode = fs::metadata(&theirs).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o500, "a folder outside was changed");
}
