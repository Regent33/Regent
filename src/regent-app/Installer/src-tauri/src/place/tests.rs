use super::*;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// A folder of its own, gone at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("regent-place-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Zoë's Regent")).unwrap();
        Self(dir)
    }

    /// Where Regent goes: a folder with an accent, a quote and a space.
    fn regent(&self) -> PathBuf {
        self.0.join("Zoë's Regent")
    }

    fn archive(&self, files: &[(&str, &str)]) -> PathBuf {
        let at = self.0.join("regent.zip");
        let mut zip = zip::ZipWriter::new(File::create(&at).unwrap());
        for (name, text) in files {
            let plain = zip::write::SimpleFileOptions::default();
            zip.start_file(*name, plain).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        at
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = patiently(|| fs::remove_dir_all(&self.0));
    }
}

fn read(at: PathBuf) -> String {
    fs::read_to_string(at).unwrap_or_else(|e| e.to_string())
}

fn names(dir: &Path) -> Vec<String> {
    let found = fs::read_dir(dir).unwrap().flatten();
    let mut names: Vec<_> = found
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Runs for `seconds` under the name of one of his programs.
fn pretend(at: PathBuf, seconds: u32) -> Child {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::copy(crate::launch::windows_program("ping.exe"), &at).unwrap();
    let mut program = Command::new(at);
    program.args(["-n", &(seconds + 1).to_string(), "127.0.0.1"]);
    program.stdout(Stdio::null()).spawn().unwrap()
}

#[test]
fn a_new_version_takes_the_place_of_the_old_one_and_the_rest_stays() {
    let d = Dir::new("new");
    let (dir, bin) = (d.regent(), d.regent().join("bin"));
    let archive = d.archive(&[("regent-cli.exe", "1"), ("gone.dll", "1")]);
    assert_eq!(put(&archive, &dir), Ok(None));
    assert_eq!(read(bin.join("regent-cli.exe")), "1");
    assert!(read(bin.join("regent.cmd")).contains(r#""%~dp0regent-cli.exe" %*"#));

    fs::write(bin.join("ffmpeg.exe"), "theirs").unwrap();
    let archive = d.archive(&[("regent-cli.exe", "2"), ("lib/new.dll", "2")]);
    assert_eq!(put(&archive, &dir), Ok(None));
    assert_eq!(read(bin.join("regent-cli.exe")), "2");
    assert_eq!(read(bin.join("lib").join("new.dll")), "2");
    assert_eq!(read(bin.join("ffmpeg.exe")), "theirs");
    assert_eq!(names(&dir), ["bin"], "something was left behind");
}

#[test]
fn what_is_no_regent_changes_nothing() {
    let d = Dir::new("none");
    let (dir, bin) = (d.regent(), d.regent().join("bin"));
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("regent-cli.exe"), "old").unwrap();
    let broken = d.0.join("broken.zip");
    fs::write(&broken, "no zip").unwrap();
    let out = d.archive(&[("../../out.txt", "x"), ("readme.txt", "x")]);
    for archive in [broken, out] {
        assert!(put(&archive, &dir).is_err());
        assert_eq!(read(bin.join("regent-cli.exe")), "old");
        assert_eq!(names(&dir), ["bin"]);
        assert!(!d.0.join("out.txt").exists() && !d.0.parent().unwrap().join("out.txt").exists());
    }
}

/// Setup was closed, or the power went, while one folder took the place of the
/// other.
#[test]
fn a_setup_that_was_broken_off_is_put_right() {
    let d = Dir::new("broken");
    let (dir, bin) = (d.regent(), d.regent().join("bin"));
    let archive = d.archive(&[("regent-cli.exe", "2")]);
    // Between the two: no `bin`, and what was in it under another name.
    let (before, after) = (dir.join("bin.before-7"), dir.join("bin.new-7"));
    fs::create_dir_all(&before).unwrap();
    fs::create_dir_all(&after).unwrap();
    fs::write(before.join("regent-cli.exe"), "1").unwrap();
    fs::write(before.join("ffmpeg.exe"), "theirs").unwrap();
    assert!(!uninstall::holds_other_files(&dir), "his own are refused");
    assert_eq!(put(&archive, &dir), Ok(None));
    assert_eq!(read(bin.join("regent-cli.exe")), "2");
    assert_eq!(read(bin.join("ffmpeg.exe")), "theirs");
    assert_eq!(names(&dir), ["bin"]);

    // Right after: the new one stands, and the old one is still there.
    fs::create_dir_all(&before).unwrap();
    fs::write(before.join("regent-cli.exe"), "1").unwrap();
    assert_eq!(put(&archive, &dir), Ok(None));
    assert_eq!(read(bin.join("regent-cli.exe")), "2");
    assert_eq!(names(&dir), ["bin"]);
}

#[test]
fn a_disk_says_how_much_is_free() {
    assert!(free(&std::env::temp_dir()).is_some_and(|free| free > 0));
    assert_eq!(free(Path::new(r"C:\no such folder here")), None);
}

/// The owner's rule: what has a window is theirs to close, and nothing that
/// isn't this Regent is ever ended.
#[test]
fn the_app_is_left_open_and_only_his_own_helpers_end() {
    let d = Dir::new("open");
    let (dir, archive) = (d.regent(), d.archive(&[("regent-cli.exe", "2")]));
    let mut app = pretend(dir.join("app").join("Regent.exe"), 20);
    let said = put(&archive, &dir).unwrap_err();
    assert!(said.contains("Close the App"), "{said}");
    assert!(app.try_wait().unwrap().is_none(), "the App was ended");
    app.kill().unwrap();
    app.wait().unwrap();

    let mut voice = pretend(dir.join("bin").join("regent-voice-server.exe"), 20);
    let mut another = pretend(d.0.join("other").join("regent-voice-server.exe"), 20);
    let mut theirs = pretend(dir.join("bin").join("their-tool.exe"), 1);
    assert_eq!(put(&archive, &dir), Ok(None));
    assert!(voice.try_wait().unwrap().is_some(), "his helper still runs");
    assert!(another.try_wait().unwrap().is_none(), "another's was ended");
    assert_eq!(theirs.wait().unwrap().code(), Some(0), "theirs was ended");
    another.kill().unwrap();
    another.wait().unwrap();
}
