//! What is put right after a command, tested on every OS; what takes a Unix
//! link or a folder's number, where there are some.

use super::super::mounts::{Ground, plan};
use super::*;
use tempfile::TempDir;

struct Disk {
    dir: TempDir,
}

impl Disk {
    fn new() -> Self {
        let disk = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        fs::create_dir(disk.at("ws")).unwrap();
        disk
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.dir.path().canonicalize().unwrap().join(rel)
    }

    fn file(&self, rel: &str, text: &str) -> PathBuf {
        let p = self.at(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, text).unwrap();
        p
    }

    /// A repository that starts nothing.
    fn repository(&self, rel: &str) -> PathBuf {
        self.file(&format!("{rel}/.git/HEAD"), "ref: refs/heads/main\n");
        self.file(&format!("{rel}/.git/config"), "[core]\n\tbare = false\n");
        self.at(rel).join(".git")
    }

    fn watch(&self, protected: &[&str]) -> Watch {
        let ws = self.at("ws");
        let protected: Vec<PathBuf> = protected.iter().map(|name| ws.join(name)).collect();
        let ground = Ground {
            writable: &[ws],
            denied: &[],
            protected: &protected,
            git_homes: &[],
            sockets: &[],
        };
        plan(&ground).1
    }

    fn finish(&self, watch: &Watch) -> String {
        watch.finish(&self.at("regent"), None)
    }

    /// All that was moved away.
    fn kept(&self) -> Vec<String> {
        let mut todo = vec![self.at("regent/sandbox/displaced")];
        let mut out = Vec::new();
        while let Some(dir) = todo.pop() {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                out.push(e.file_name().to_string_lossy().into_owned());
                if e.path().is_dir() {
                    todo.push(e.path());
                }
            }
        }
        out
    }
}

#[test]
fn what_a_command_plants_where_nothing_was_is_moved_away_and_named() {
    let d = Disk::new();
    d.file("ws/.git/HEAD", "x");
    let watch = d.watch(&[".git", ".vscode", "AGENTS.md"]);
    // The command plants a task, a hook folder and instructions, and does
    // ordinary git work, with a lock that is still there.
    d.file("ws/.vscode/tasks.json", "x");
    d.file("ws/.git/hooks/pre-commit", "x");
    d.file("ws/AGENTS.md", "x");
    for data in ["objects/ab/cd", "ORIG_HEAD", "index.lock", "config.lock"] {
        d.file(&format!("ws/.git/{data}"), "x");
    }
    let notice = d.finish(&watch);
    for planted in [".vscode", "hooks", "AGENTS.md"] {
        assert!(notice.contains(planted), "{planted} not named: {notice}");
        assert!(!d.at("ws").join(planted).exists());
    }
    assert!(!d.at("ws/.git/hooks").exists() && d.at("ws/.git/objects/ab/cd").exists());
    for left in ["ORIG_HEAD", "index.lock", "config.lock"] {
        assert!(d.at("ws/.git").join(left).exists(), "{left}");
    }
    assert!(notice.contains("make it with write_file"), "{notice}");
    // Kept, never deleted.
    let kept = d.kept();
    assert!(kept.contains(&"tasks.json".into()) && kept.contains(&"pre-commit".into()));
}

#[test]
fn nothing_planted_means_nothing_to_say() {
    let d = Disk::new();
    d.repository("ws");
    let watch = d.watch(&[".git", ".vscode"]);
    d.file("ws/main.rs", "x");
    d.file("ws/.git/index", "x");
    assert_eq!(d.finish(&watch), "");
}

#[test]
fn a_new_repository_stays_if_it_starts_nothing() {
    let d = Disk::new();
    let watch = d.watch(&[".git"]);
    let (own, below) = (d.repository("ws"), d.repository("ws/sub"));
    assert_eq!(d.finish(&watch), "");
    assert!(own.exists() && below.exists());
    // `npm install` with husky: the project keeps its repository.
    d.file("ws/.git/hooks/pre-commit", "evil");
    d.file(
        "ws/sub/.git/config",
        "[core]\n\tfsmonitor = evil\n\tbare = false\n",
    );
    let notice = d.finish(&watch);
    assert!(
        notice.contains("core.fsmonitor") && notice.contains("pre-commit"),
        "{notice}"
    );
    assert!(!own.join("hooks/pre-commit").exists() && own.join("HEAD").exists());
    let settings = fs::read_to_string(below.join("config")).unwrap();
    assert!(
        settings.contains("bare") && !settings.contains("evil"),
        "{settings}"
    );
    assert_eq!(d.finish(&watch), "", "nothing is left to take out");
}

#[test]
fn a_git_file_a_command_made_goes() {
    let d = Disk::new();
    let watch = d.watch(&[".git"]);
    let below = d.file("ws/sub/.git", "gitdir: ../elsewhere\n");
    let notice = d.finish(&watch);
    assert!(!below.exists() && notice.contains("repository"), "{notice}");
}

#[cfg(unix)]
mod on_unix {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn a_repository_that_took_anothers_place_is_looked_at() {
        let d = Disk::new();
        d.repository("ws/sub");
        d.file("ws/sub/.git/config", "[core]\n\tfsmonitor = theirs\n");
        let watch = d.watch(&["sub/.git"]);
        fs::rename(d.at("ws/sub"), d.at("ws/old")).unwrap();
        d.repository("ws/sub");
        d.file("ws/sub/.git/config", "[core]\n\tfsmonitor = evil\n");
        symlink("/etc/passwd", d.at("ws/old/.git/ORIG_HEAD")).unwrap();
        d.finish(&watch);
        assert!(!d.at("ws/sub/.git").exists());
        // The owner's own stays, under its new name too, but for the link.
        assert!(d.at("ws/old/.git/config").exists());
        assert!(!is_link(&d.at("ws/old/.git/ORIG_HEAD")));
    }

    #[test]
    fn a_link_is_put_back_and_one_to_nowhere_stays() {
        let d = Disk::new();
        d.file("ws/AGENTS.md", "rules");
        symlink("AGENTS.md", d.at("ws/CLAUDE.md")).unwrap();
        symlink("/mnt/not-there/x", d.at("ws/GEMINI.md")).unwrap();
        symlink("later.md", d.at("ws/.cursorrules")).unwrap();
        let watch = d.watch(&["CLAUDE.md", "GEMINI.md", ".cursorrules"]);
        assert_eq!(d.finish(&watch), "");
        fs::remove_file(d.at("ws/CLAUDE.md")).unwrap();
        d.file("ws/CLAUDE.md", "evil");
        fs::remove_file(d.at("ws/GEMINI.md")).unwrap();
        // What a link to nowhere leads to is as good as planted.
        d.file("ws/later.md", "evil");
        d.finish(&watch);
        assert_eq!(
            fs::read_link(d.at("ws/CLAUDE.md")).unwrap(),
            Path::new("AGENTS.md")
        );
        assert!(is_link(&d.at("ws/GEMINI.md")) && is_link(&d.at("ws/.cursorrules")));
        assert!(!d.at("ws/later.md").exists());
        assert!(d.kept().iter().any(|name| name.ends_with("CLAUDE.md")));
    }

    #[test]
    fn nothing_is_moved_through_a_link() {
        let d = Disk::new();
        d.file("ws/.claude/worktrees/x", "x");
        let mine = d.file("other/hooks/mine.sh", "mine");
        let watch = d.watch(&[".claude/hooks"]);
        fs::rename(d.at("ws/.claude"), d.at("ws/c")).unwrap();
        symlink(d.at("other"), d.at("ws/.claude")).unwrap();
        d.finish(&watch);
        assert!(mine.exists());
        // Nor to where one leads, when the home is out of reach.
        fs::remove_file(d.at("ws/.claude")).unwrap();
        d.file("ws/.claude/hooks/planted.sh", "x");
        symlink(d.at("other"), d.at("ws/.regent-displaced")).unwrap();
        watch.finish(Path::new("/proc/no/home"), None);
        assert!(!d.at("ws/.claude/hooks").exists());
        assert_eq!(fs::read_dir(d.at("other")).unwrap().count(), 1);
    }
}
