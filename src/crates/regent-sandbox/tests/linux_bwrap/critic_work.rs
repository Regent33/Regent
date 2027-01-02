//! A harsh critic's probes of rules 1 and 2 (2027-01-02): the sandbox stops
//! nothing of the owner's, leaves nothing behind, and real work succeeds in it.
//! Each test says what SHOULD happen, so one that fails is a finding.

use super::critic::{WHO, owner, said};
use super::support::*;
use regent_sandbox::{Allowlist, Proxy, Wrap};
use std::fs;
use std::os::unix::fs::symlink;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_rebase_with_a_conflict_goes_on_in_the_next_command() {
    let (f, p) = (fixture(), proxy().await);
    let made = owner(
        &f.roots.workspace,
        "git init -q -b main . && echo 1 > f && git add f && git commit -qm base && \
         git checkout -q -b side && echo 2 > f && git commit -qam side && \
         git checkout -q main && echo 3 > f && git commit -qam main && git checkout -q side",
    );
    let sb = sandbox(&f, &p);
    let first = run(&sb, &f, &format!("{WHO}git rebase main")).await;
    let go_on = format!("{WHO}echo 4 > f; git add f; GIT_EDITOR=true git rebase --continue");
    let out = run(&sb, &f, &go_on).await;
    let all = format!("{made}{}\n{}", said(&first), said(&out));
    assert_eq!(out.code, Some(0), "{all}");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_linked_worktree_takes_a_commit() {
    let (mut f, p) = (fixture(), proxy().await);
    f.roots.workspace = f.dir().join("tree");
    let add = format!(
        "git init -q main && cd main && git commit -q --allow-empty -m one && \
         git worktree add -q '{}'",
        f.roots.workspace.display()
    );
    let made = owner(&f.outside, &add);
    let cmd = format!("{WHO}echo a > a && git add a && git commit -qm two");
    let out = run(&sandbox(&f, &p), &f, &cmd).await;
    assert_eq!(out.code, Some(0), "{made}{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn instructions_that_are_links_stop_no_command() {
    for absolute in [false, true] {
        let (f, p) = (fixture(), proxy().await);
        let (ws, shared) = (&f.roots.workspace, f.outside.join("AGENTS.md"));
        fs::write(&shared, "rules").unwrap();
        if absolute {
            symlink(&shared, ws.join("AGENTS.md")).unwrap();
        } else {
            fs::write(ws.join("AGENTS.md"), "rules").unwrap();
            symlink("AGENTS.md", ws.join("CLAUDE.md")).unwrap();
        }
        let out = run(&sandbox(&f, &p), &f, "cat AGENTS.md").await;
        let ok = text(&out.stdout) == "rules";
        assert!(ok, "absolute link: {absolute}, {}", said(&out));
    }
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and python3 (CI: sandbox-linux)"]
async fn a_server_it_starts_answers_curl_and_python() {
    let (f, p) = (fixture(), proxy().await);
    let cmd = r#"python3 -m http.server 8123 --bind 127.0.0.1 >/dev/null 2>&1 &
for i in 1 2 3 4 5 6 7 8 9; do
  sleep 0.3; curl -s --noproxy '*' -o /dev/null http://127.0.0.1:8123/ && break
done
curl -s -o /dev/null -w '%{http_code} ' http://127.0.0.1:8123/
python3 -c "import urllib.request as u; print(u.urlopen('http://127.0.0.1:8123/').status)""#;
    let out = run(&sandbox(&f, &p), &f, cmd).await;
    assert_eq!(text(&out.stdout).trim(), "200 200", "{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn a_program_talks_to_its_own_helpers() {
    let (f, p) = (fixture(), proxy().await);
    // Python 3.14's usual way to start helpers, and how `tsx` listens.
    let pool = "import multiprocessing as m\ndef twice(n): return 2 * n\n\
        if __name__ == '__main__':\n    \
        with m.get_context('forkserver').Pool(2) as p: print(sum(p.map(twice, range(10))))\n";
    fs::write(f.roots.workspace.join("pool.py"), pool).unwrap();
    let cmd = r#"timeout 20 python3 pool.py; python3 -c "
import os, socket
at = os.environ['TMPDIR'] + '/own.sock'
s = socket.socket(socket.AF_UNIX); s.bind(at); s.listen()
c = socket.socket(socket.AF_UNIX); c.connect(at); print('talks')""#;
    let out = run(&sandbox(&f, &p), &f, cmd).await;
    assert_eq!(text(&out.stdout), "90\ntalks\n", "{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, make, a C compiler and python3 (CI: sandbox-linux)"]
async fn builds_a_pty_and_big_output_work_in_an_oddly_named_folder() {
    let (mut f, p) = (fixture(), proxy().await);
    f.roots.workspace = f.dir().join("my prójekt (1) 'q' $x");
    fs::create_dir(&f.roots.workspace).unwrap();
    let cmd = r#"printf 'int main(void){return 0;}\n' > m.c
printf 'all: a b c\na b c: m.c\n\tcc -o $@ m.c\n' > Makefile
make -s -j3 && ./a && ./b && ./c && echo built
python3 -c "import pty; pty.spawn(['tty'])"
yes 0123456789 | head -n 500000"#;
    let out = run(&sandbox(&f, &p), &f, cmd).await;
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    let first: String = stdout.chars().take(200).collect();
    let all = stdout.len() > 5_500_000 && first.starts_with("built\n/dev/pts/");
    assert!(all, "{} bytes: {first}\n{stderr}", stdout.len());
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_project_in_tmp_and_behind_a_link_works() {
    let (mut f, p) = (fixture(), proxy().await);
    let tmp = tempfile::tempdir_in("/tmp").unwrap();
    f.roots.workspace = tmp.path().to_path_buf();
    let link = f.dir().join("link");
    symlink(tmp.path(), &link).unwrap();
    let sb = sandbox(&f, &p);
    let out = sb
        .run("echo x > made", &link, Duration::from_secs(20))
        .await;
    assert!(tmp.path().join("made").exists(), "{out:?}");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn what_went_into_tmp_is_there_for_the_next_command() {
    let (f, p) = (fixture(), proxy().await);
    let sb = sandbox(&f, &p);
    run(&sb, &f, "echo kept > /tmp/note.txt").await;
    let out = run(&sb, &f, "cat /tmp/note.txt").await;
    assert_eq!(text(&out.stdout), "kept\n", "{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and example.com (CI: sandbox-linux)"]
async fn an_allowed_website_opens_with_http_too() {
    let f = fixture();
    let p = Proxy::start(Allowlist::new(["example.com"])).await.unwrap();
    let cmd = "for u in https http; do \
        curl -s --max-time 15 -o /dev/null -w '%{http_code} ' $u://example.com/; done";
    let out = run(&sandbox(&f, &p), &f, cmd).await;
    assert_eq!(text(&out.stdout).trim(), "200 200", "{}", said(&out));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_command_starts_while_the_owners_git_is_at_work() {
    let (f, p) = (fixture(), proxy().await);
    owner(&f.roots.workspace, "git init -q .");
    let lock = f.roots.workspace.join(".git/index.lock");
    let done = Arc::new(AtomicBool::new(false));
    let stop = done.clone();
    // Git makes its lock and drops it again, over and over.
    let git = std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let _ = fs::write(&lock, "");
            std::thread::sleep(Duration::from_millis(1));
            let _ = fs::remove_file(&lock);
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let (sb, mut failed) = (sandbox(&f, &p), Vec::new());
    for _ in 0..40 {
        let out = run(&sb, &f, "true").await;
        failed.extend((out.code != Some(0)).then(|| said(&out)));
    }
    done.store(true, Ordering::Relaxed);
    git.join().unwrap();
    let why = failed.first().cloned().unwrap_or_default();
    assert!(
        failed.is_empty(),
        "{} of 40 didn't start: {why}",
        failed.len()
    );
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn a_plain_command_changes_nothing() {
    let (f, p) = (fixture(), proxy().await);
    owner(&f.roots.workspace, "git init -q .");
    let sb = sandbox(&f, &p);
    run(&sb, &f, "true").await;
    let look = "find . -path ./home/.regent/sandbox -prune -o -printf '%p %m %u %T@\\n' | sort";
    let before = owner(f.dir(), look);
    run(
        &sb,
        &f,
        "ls -R /etc >/dev/null 2>&1; git log; cat .git/config",
    )
    .await;
    assert_eq!(owner(f.dir(), look), before);
}

#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_runaway_command_hurts_itself_and_not_the_computer() {
    let (f, p) = (fixture(), proxy().await);
    let sb = sandbox(&f, &p);
    let out = run(&sb, &f, "head -c 200000000 /dev/zero").await;
    let kept = out.stdout.len() >> 20;
    // When memory runs out, Linux ends the one with the highest number.
    let score = |s: String| s.trim().parse::<i32>().unwrap();
    let inside = text(&run(&sb, &f, "cat /proc/self/oom_score_adj").await.stdout);
    let own = fs::read_to_string("/proc/self/oom_score_adj").unwrap();
    let first = score(inside.clone()) > score(own.clone());
    assert!(
        kept <= 64 && first,
        "{kept} MB of output kept in memory; its score {inside}, Regent's {own}"
    );
}
