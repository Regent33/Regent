//! What a killed Regent leaves, and what one that lives keeps.

use super::super::mounts::{Ground, plan};
use super::*;
use std::io::{Read, Seek};

fn watched(ws: &Path, protected: &[PathBuf]) -> Left {
    let (_, watch) = plan(&Ground {
        writable: &[ws.to_path_buf()],
        denied: &[],
        protected,
        git_homes: &[],
        sockets: &[],
    });
    Left {
        watch,
        ..Left::default()
    }
}

/// As a killed Regent leaves it: nobody holds the lock any more.
fn killed(record: Record) {
    // Read through its own handle: Windows keeps others from a locked file.
    let (path, mut file, mut text) = (record.path.clone(), &record.file, String::new());
    file.rewind().unwrap();
    file.read_to_string(&mut text).unwrap();
    drop(record);
    fs::write(path, text).unwrap();
}

#[test]
fn what_a_dead_regent_left_is_finished_and_a_living_ones_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let (home, ws) = (dir.path().join("regent"), dir.path().join("ws"));
    let temp = dir.path().join("regent-sandbox-7/one");
    for made in [&home.join("sandbox"), &ws, &temp] {
        fs::create_dir_all(made).unwrap();
    }
    let planted = ws.join("AGENTS.md");
    let left = watched(&ws, std::slice::from_ref(&planted));
    let living = Record::write(&home, "net", &left).unwrap();
    fs::write(&planted, "x").unwrap();
    assert_eq!(sweep(&home), 0, "its Regent lives");
    assert!(planted.exists());

    killed(living);
    let used = Left {
        temp: Some(temp.clone()),
        ..Left::default()
    };
    killed(Record::write(&home, "temp", &used).unwrap());
    fs::write(home.join("sandbox/grants.json"), "{}").unwrap();
    assert_eq!(sweep(&home), 2);
    assert!(!planted.exists() && !temp.exists());
    let names = fs::read_dir(home.join("sandbox")).unwrap().flatten();
    let mut names: Vec<_> = names.map(|e| e.file_name()).collect();
    names.sort();
    assert_eq!(names, ["displaced", "grants.json"], "what isn't ours stays");
}

/// It may have been dead for days.
#[test]
fn what_the_owner_made_since_then_stays() {
    let dir = tempfile::tempdir().unwrap();
    let (home, ws) = (dir.path().join("regent"), dir.path().join("ws"));
    fs::create_dir_all(home.join("sandbox")).unwrap();
    fs::create_dir(&ws).unwrap();
    let theirs = ws.join("AGENTS.md");
    let record = Record::write(&home, "net", &watched(&ws, std::slice::from_ref(&theirs)));
    let record = record.unwrap();
    let path = record.path.clone();
    killed(record);
    let died = SystemTime::now() - Duration::from_secs(3600);
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(died).unwrap();
    drop(file);
    fs::write(&theirs, "theirs").unwrap();
    assert_eq!(sweep(&home), 1);
    assert!(theirs.exists());
}

#[test]
fn only_a_sandboxs_own_temp_folder_is_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("regent");
    fs::create_dir_all(home.join("sandbox")).unwrap();
    let other = dir.path().join("other");
    fs::create_dir(&other).unwrap();
    let left = Left {
        temp: Some(other.clone()),
        ..Left::default()
    };
    killed(Record::write(&home, "temp", &left).unwrap());
    assert_eq!(sweep(&home), 1);
    assert!(other.exists());
}
