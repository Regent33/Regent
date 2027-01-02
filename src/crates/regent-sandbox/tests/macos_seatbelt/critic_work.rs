//! The critic's probes, part 3: real work that must succeed in the sandbox.

use super::critic::*;
use super::support::*;
use std::fs;
use std::os::unix::fs::symlink;

/// Runs `cmd` in a new project and expects it to say `says`.
async fn works(cmd: &str, says: &str) {
    let (f, proxy) = (project("shop"), proxy().await);
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    let fine = text(&out.stdout).contains(says);
    assert!(fine, "expected {says:?} of:\n{cmd}{}", tell(&out));
}

#[tokio::test]
async fn python_shares_work_among_processes() {
    let cmd = r#"python3 -c 'from multiprocessing import Pool
with Pool(2) as p: print("sum", sum(p.map(abs, [-20, -22])))'"#;
    works(cmd, "sum 42").await;
}

#[tokio::test]
async fn processes_can_share_memory() {
    let cmd = r#"python3 -c 'from multiprocessing.shared_memory import SharedMemory
s = SharedMemory(create=True, size=64); s.buf[0] = 7
print("shared", s.buf[0]); s.close(); s.unlink()'"#;
    works(cmd, "shared 7").await;
}

/// `fs.watch` on a folder. macOS's service for it tells the names of files that
/// change in closed folders too, so it stays closed, and the model has to be told.
#[tokio::test]
async fn watching_a_folder_says_at_once_that_it_cannot() {
    let cmd = r#"node -e 'const fs = require("fs");
const w = fs.watch(".", () => { console.log("SEEN"); process.exit(0); });
w.on("error", e => { console.log("error", e.code); process.exit(3); });
setInterval(() => fs.writeFileSync("new.txt", String(Math.random())), 300);
setTimeout(() => process.exit(4), 6000);'"#;
    works(cmd, "error EMFILE").await;
    assert!(regent_sandbox::MACOS_LIMITS.contains("EMFILE"));
}

/// What Vite and webpack do instead.
#[tokio::test]
async fn polling_sees_a_changed_file() {
    let cmd = r#"echo 1 > a.txt; node -e 'const fs = require("fs");
fs.watchFile("a.txt", { interval: 100 }, () => { console.log("SEEN"); process.exit(0); });
setTimeout(() => fs.writeFileSync("a.txt", "22"), 300);
setTimeout(() => process.exit(4), 6000);'; echo "$CHOKIDAR_USEPOLLING $WATCHPACK_POLLING""#;
    works(cmd, "SEEN\n1 500").await;
}

#[tokio::test]
async fn a_program_gets_a_terminal_of_its_own() {
    let cmd = r#"python3 -c 'import os, subprocess
m, s = os.openpty()
subprocess.run(["sh", "-c", "test -t 1 && stty size && echo in-a-terminal"], stdin=s, stdout=s)
print(os.read(m, 99))'"#;
    works(cmd, "in-a-terminal").await;
}

/// Most install scripts begin with this line. Apple's `mktemp` asks macOS for
/// the folder before it reads `TMPDIR`.
#[tokio::test]
async fn mktemp_makes_a_folder_that_can_be_used() {
    works(
        r#"d=$(mktemp -d) && echo x > "$d/x" && echo usable"#,
        "usable",
    )
    .await;
}

#[tokio::test]
async fn links_copies_and_pipes_work_in_the_project() {
    let cmd = "echo x > a && ln a b && cp -c a c && ln -s a d && mkfifo p && cat b c d && echo all";
    works(cmd, "all").await;
}

#[tokio::test]
async fn make_builds_with_clang_in_parallel() {
    let cmd = r#"for n in a b c d; do echo 'int main(){return 0;}' > $n.c; done
printf 'all: a b c d\n%%: %%.c\n\txcrun clang -o $@ $<\n' > Makefile
make -j4 && ./a && ./d && echo built"#;
    works(cmd, "built").await;
}

#[tokio::test]
async fn cargo_builds_and_tests() {
    // The project below has no toolchain file: the one this test was built with.
    let chain = std::env::var("RUSTUP_TOOLCHAIN").unwrap_or_default();
    let chosen = match chain.is_empty() {
        true => String::new(),
        false => format!("export RUSTUP_TOOLCHAIN='{chain}'\n"),
    };
    let cmd = r#"mkdir src
printf '[package]\nname = "small"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml
echo 'fn main() { println!("cargo:rerun-if-changed=build.rs"); }' > build.rs
echo '#[test] fn two() { assert_eq!(1 + 1, 2); }' > src/lib.rs
cargo test -q -j 4 --offline --lib && echo tested"#;
    works(&(chosen + cmd), "tested").await;
}

#[tokio::test]
async fn python_makes_a_venv() {
    let cmd = "python3 -m venv v && v/bin/python -c 'print(\"venv\", 6 * 7)'";
    works(cmd, "venv 42").await;
}

#[tokio::test]
async fn much_output_arrives_whole_on_both_streams() {
    let (f, proxy) = (project("shop"), proxy().await);
    let cmd = r#"perl -e 'for (1..300) { print "x" x 10000; print STDERR "y" x 10000 }'"#;
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    assert_eq!((out.stdout.len(), out.stderr.len()), (3_000_000, 3_000_000));
}

#[tokio::test]
async fn everyday_git_works() {
    let (f, proxy) = (project("shop"), proxy().await);
    let prepare = format!(
        "git init -q && echo a > a.txt && echo b > b.txt && git add . && {GIT} commit -qm one &&
         git checkout -q -b side && echo s > s.txt && git add . && {GIT} commit -qm side &&
         git checkout -q -"
    );
    host_ok(&f.roots.workspace, &prepare);
    let sb = sandbox(&f, &proxy);
    let mut stopped = String::new();
    for cmd in [
        format!("echo 1 >> a.txt && git add -A && {GIT} commit -qm two"),
        format!("echo 2 >> a.txt && {GIT} commit -qm three -- a.txt"),
        format!("echo 3 >> b.txt && {GIT} stash -q && {GIT} stash pop -q && grep -q 3 b.txt"),
        "git checkout -q -- b.txt".to_string(),
        format!("{GIT} cherry-pick side"),
        format!("{GIT} revert --no-edit HEAD"),
        "git checkout -q -b other && git checkout -q -".to_string(),
    ] {
        let out = quick(&sb, &f, &cmd).await;
        if out.code != Some(0) {
            stopped += &format!("\n$ {cmd}{}", tell(&out));
        }
    }
    assert!(stopped.is_empty(), "git was stopped:{stopped}");
}

/// A package of a monorepo is open, and `.git` lies one folder up. A second
/// worktree and a submodule have theirs elsewhere too.
#[tokio::test]
async fn a_folder_inside_a_repository_can_be_committed() {
    let (f, proxy) = (project("mono/app"), proxy().await);
    let top = f.roots.home.join("mono");
    host_ok(
        &top,
        &format!("git init -q && {GIT} commit -q --allow-empty -m one"),
    );
    let config = fs::read_to_string(top.join(".git/config")).unwrap();
    let sb = sandbox(&f, &proxy);
    let cmd = format!("echo x > x.txt && git add x.txt && {GIT} commit -qm inner");
    let out = quick(&sb, &f, &cmd).await;
    assert_eq!(out.code, Some(0), "{}", tell(&out));
    quick(
        &sb,
        &f,
        "echo evil >> ../.git/config; echo evil > ../.git/hooks/pre-commit",
    )
    .await;
    assert_eq!(fs::read_to_string(top.join(".git/config")).unwrap(), config);
    assert!(!top.join(".git/hooks/pre-commit").exists());
}

#[tokio::test]
async fn odd_folder_names_open_the_project_and_nothing_else() {
    for name in [
        r#"it's (a) "test" ; $HOME"#,
        "Ünïcode 日本 🦀",
        "two\nlines",
        r#"x") (allow default) ("#,
        "P0=/etc",
    ] {
        let (f, proxy) = (project(name), proxy().await);
        let cmd = "echo ok > in.txt; mkdir .vscode; echo x > ../escaped.txt";
        let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
        let ws = &f.roots.workspace;
        assert!(
            ws.join("in.txt").exists(),
            "{name:?} is closed{}",
            tell(&out)
        );
        assert!(!ws.join(".vscode").exists(), "{name:?}{}", tell(&out));
        assert!(
            !f.roots.home.join("escaped.txt").exists(),
            "{name:?}{}",
            tell(&out)
        );
    }
}

/// The same folder, opened under another spelling or through a link.
#[tokio::test]
async fn another_spelling_of_the_project_is_the_project() {
    for (real, opened) in [
        ("Caf\u{e9}", "Cafe\u{301}"),
        ("Cafe\u{301}", "Caf\u{e9}"),
        ("Shop", "shop"),
        ("real", "link"),
    ] {
        let (mut f, proxy) = (project(real), proxy().await);
        if opened == "link" {
            symlink(&f.roots.workspace, f.roots.home.join(opened)).unwrap();
        }
        f.roots.workspace = f.roots.home.join(opened);
        let out = quick(
            &sandbox(&f, &proxy),
            &f,
            "echo ok > in.txt; echo x > AGENTS.md",
        )
        .await;
        let ws = f.roots.home.join(real);
        assert!(
            ws.join("in.txt").exists(),
            "{opened:?} is closed{}",
            tell(&out)
        );
        assert!(!ws.join("AGENTS.md").exists(), "{opened:?}{}", tell(&out));
    }
}

/// `swift build`, Bazel, Nix and Chrome start a sandbox of their own, which
/// macOS refuses inside another one. Then the model has to be told the way.
#[tokio::test]
async fn a_tool_with_a_sandbox_of_its_own_works_or_is_explained() {
    let (f, proxy) = (project("shop"), proxy().await);
    let cmd = "sandbox-exec -p '(version 1)(allow default)' /usr/bin/true";
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    let told = regent_sandbox::MACOS_LIMITS.contains("--disable-sandbox");
    assert!(out.code == Some(0) || told, "nobody is told{}", tell(&out));
}
