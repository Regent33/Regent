//! With the computer's own git, whose indexes these are.

use super::*;
use std::io::Write;
use std::process::Stdio;

/// Runs git in `repo`; what it said.
fn run(repo: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    let out = git(repo).args(who).args(args).output().unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A repository with a file and a commit, and the folder it is in.
fn project() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    #[cfg(windows)]
    let root = PathBuf::from(crate::domain::paths::normalize(&root.to_string_lossy()));
    let work = root.join("work");
    repository(&work);
    (dir, work)
}

fn repository(at: &Path) {
    fs::create_dir_all(at).unwrap();
    run(at, &["init", "-q"]);
    fs::write(at.join("a.txt"), "a").unwrap();
    run(at, &["add", "a.txt"]);
    run(at, &["commit", "-qm", "first"]);
}

#[test]
fn one_a_command_adds_is_taken_out_and_the_rest_stays() {
    let (_dir, work) = project();
    let before = Nested::now(&[work.join(".git"), work.join(".vscode")]);
    assert_eq!(before.units(), Vec::<PathBuf>::new());

    repository(&work.join("deep/sub"));
    fs::write(work.join("b.txt"), "b").unwrap();
    fs::write(work.join("c.txt"), "c").unwrap();
    for version in ["2", "3", "4"] {
        run(&work, &["update-index", "--index-version", version]);
        run(&work, &["add", "deep", "b.txt"]);
        // Not added yet, only noted: a longer entry, as version 3 has them.
        run(&work, &["add", "-N", "c.txt"]);
        let said = before.put_back();
        assert!(
            said.contains("taken out again") && said.contains("sub"),
            "{version}: {said}"
        );
        assert_eq!(
            run(&work, &["ls-files"]),
            "a.txt\nb.txt\nc.txt\n",
            "{version}"
        );
        assert!(work.join("deep/sub/.git/config").is_file());
        assert_eq!(before.put_back(), "", "{version}");
    }
}

#[test]
fn an_owners_submodule_stays_and_is_guarded() {
    let (_dir, work) = project();
    repository(&work.join("sub"));
    repository(&work.join("sub/inner"));
    run(&work.join("sub"), &["add", "inner"]);
    run(&work, &["add", "sub"]);
    let before = Nested::now(&[work.join(".git")]);
    let guarded = [work.join("sub/.git"), work.join("sub").join("inner/.git")];
    assert_eq!(before.units(), guarded);
    assert_eq!(before.put_back(), "");

    // One more, noted by the submodule: git would go on into it.
    repository(&work.join("sub/evil"));
    run(&work.join("sub"), &["add", "evil"]);
    let said = before.put_back();
    assert!(said.contains("evil") && !said.contains("inner"), "{said}");
    assert_eq!(run(&work.join("sub"), &["ls-files"]), "a.txt\ninner\n");
}

/// What a checkout or a pull brings: an entry, and nothing there yet.
#[test]
fn an_entry_without_a_repository_stays() {
    let (_dir, work) = project();
    let before = Nested::now(&[work.join(".git")]);
    let id = run(&work, &["rev-parse", "HEAD"]);
    let entry = format!("160000,{},sub", id.trim());
    run(&work, &["update-index", "--add", "--cacheinfo", &entry]);
    fs::create_dir(work.join("sub")).unwrap();
    assert_eq!(before.put_back(), "");
    // Known from the next command on, so a repository put there is noticed.
    let next = Nested::now(&[work.join(".git")]);
    assert_eq!(next.units(), [work.join("sub/.git")]);
}

/// An index a command broke is put aside: it could hold anything. The last
/// commit's is there instead, and no file was touched.
#[test]
fn an_index_that_cannot_be_read_is_put_aside() {
    let (_dir, work) = project();
    fs::write(work.join("b.txt"), "b").unwrap();
    let before = Nested::now(&[work.join(".git")]);
    let index = work.join(".git/index");
    fs::write(&index, "nothing git wrote").unwrap();
    assert!(before.put_back().contains("put aside"));
    assert_eq!(run(&work, &["ls-files"]), "a.txt\n");
    assert!(work.join("b.txt").is_file() && work.join(".git/index.put-aside").is_file());
    assert_eq!(before.put_back(), "");
}

/// A name that isn't UTF-8, and an entry whose name lies in another file: each
/// made Regent give up on the whole index, and the owner's next `git status`
/// ran the code of the plain one beside it (blind test, 2026-12-29).
#[test]
fn nothing_beside_it_keeps_a_repository_in() {
    for trick in ["a broken name", "a split index"] {
        let (_dir, work) = project();
        let before = Nested::now(&[work.join(".git")]);
        repository(&work.join("sub"));
        run(&work, &["add", "sub"]);
        if trick == "a split index" {
            run(&work, &["update-index", "--split-index"]);
        } else {
            let id = run(&work, &["rev-parse", "HEAD"]);
            let mut child = (git(&work).args(["update-index", "-z", "--index-info"]))
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            let entry = [b"160000 ", id.trim().as_bytes(), b"\t\xff\xfeodd\0"].concat();
            child.stdin.take().unwrap().write_all(&entry).unwrap();
            assert!(child.wait().unwrap().success());
        }
        let said = before.put_back();
        assert!(!said.is_empty(), "{trick}");
        let listed = git(&work).args(["ls-files", "-z"]).output().unwrap();
        let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
        assert!(
            listed.contains("a.txt") && !listed.contains("sub"),
            "{trick}: {listed:?}"
        );
        assert!(work.join("sub/.git").is_dir());
    }
}

/// The owner's own split index can't be read here, and stays.
#[test]
fn an_owners_index_that_was_never_readable_is_left_alone() {
    let (_dir, work) = project();
    run(&work, &["update-index", "--split-index"]);
    let before = Nested::now(&[work.join(".git")]);
    let index = fs::read(work.join(".git/index")).unwrap();
    assert_eq!(before.put_back(), "");
    assert_eq!(fs::read(work.join(".git/index")).unwrap(), index);
}

/// `cargo test --release -p regent-sandbox nested -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn what_a_look_costs_with_100_000_files() {
    let (_dir, work) = project();
    let id = run(&work, &["rev-parse", "HEAD:a.txt"]);
    let mut child = (git(&work).args(["update-index", "--index-info"]))
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to = child.stdin.take().unwrap();
    for i in 0..100_000 {
        let name = format!("src/some/folder{}/a-file-with-a-usual-name-{i}.rs", i / 100);
        writeln!(to, "100644 {}\t{name}", id.trim()).unwrap();
    }
    drop(to);
    assert!(child.wait().unwrap().success());
    let units = [work.join(".git")];
    let size = fs::metadata(work.join(".git/index")).unwrap().len();
    let began = std::time::Instant::now();
    for _ in 0..20 {
        assert_eq!(Nested::now(&units).put_back(), "");
    }
    println!(
        "{size} bytes; before and after one command: {:?}",
        began.elapsed() / 20
    );
}
