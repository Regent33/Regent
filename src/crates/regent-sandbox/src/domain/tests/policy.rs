use super::*;
use std::fs;
use tempfile::TempDir;

struct Env {
    _dir: TempDir,
    roots: Roots,
}

/// A fake home with every default secret in it, and a workspace beside them.
fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let roots = Roots {
        regent_home: home.join(".regent"),
        workspace: home.join("work").join("proj"),
        turn_tmp: dir.path().join("turn-tmp"),
        home,
    };
    for d in [&roots.workspace, &roots.turn_tmp] {
        fs::create_dir_all(d).unwrap();
    }
    for rel in SECRETS {
        let p = roots.home.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, "secret").unwrap();
    }
    fs::write(roots.workspace.join("main.rs"), "fn main() {}").unwrap();
    Env { _dir: dir, roots }
}

const SECRETS: &[&str] = &[
    ".ssh/id_ed25519",
    ".aws/credentials",
    ".gnupg/private-keys-v1.d/k.key",
    ".config/gcloud/credentials.db",
    "AppData/Roaming/gcloud/credentials.db",
    ".regent/.env",
    ".regent/mcp-tokens/github.json",
    "AppData/Local/Google/Chrome/User Data/Default/Cookies",
    "AppData/Local/Microsoft/Edge/User Data/Default/Login Data",
    "AppData/Roaming/Mozilla/Firefox/Profiles/x.default/logins.json",
    "Library/Application Support/Google/Chrome/Default/Cookies",
    ".config/google-chrome/Default/Cookies",
    ".mozilla/firefox/x.default/logins.json",
];

/// Windows' own folders aren't closed on a Mac, where nobody has them
/// (`signins::NOT_ON_A_MAC`).
fn is_here(rel: &str) -> bool {
    !cfg!(target_os = "macos") || !["AppData/", ".var/"].iter().any(|f| rel.starts_with(f))
}

/// Makes `link` lead to `target`: a symlink on Unix, a junction on Windows
/// (a junction needs no admin rights).
fn link(link: &Path, target: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let out = std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "mklink: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}

#[test]
fn default_policy_denies_secret_paths() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    for rel in SECRETS.iter().filter(|rel| is_here(rel)) {
        let path = e.roots.home.join(rel);
        assert!(!p.can_read(&path), "read {rel}");
        assert!(!p.can_write(&path), "write {rel}");
    }
    // The folders themselves, and a file that does not exist yet.
    for rel in [".ssh", ".aws", ".regent/mcp-tokens", ".ssh/new_key"] {
        assert!(!p.can_read(&e.roots.home.join(rel)), "read {rel}");
    }
}

#[test]
fn default_policy_lets_the_session_work_in_its_folders() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let ws = &e.roots.workspace;
    assert!(p.can_read(&ws.join("main.rs")));
    assert!(p.can_write(&ws.join("main.rs")));
    assert!(p.can_write(&ws.join("new").join("file.txt")));
    assert!(p.can_write(&e.roots.turn_tmp.join("scratch")));
    assert!(
        p.can_read(&e.roots.home.join("work").join("other.txt")),
        "other files stay readable"
    );
    assert!(!p.can_write(&e.roots.home.join("work").join("other.txt")));
    assert!(!p.can_write(&e.roots.home.join(".bashrc")));
    assert_eq!(p.writable().len(), 2);
    assert!(
        !p.allowlist().allows("example.com"),
        "the network is closed by default"
    );
}

#[test]
fn a_workspace_that_holds_home_still_cannot_reach_the_secrets() {
    let e = env();
    let roots = Roots {
        workspace: e.roots.home.clone(),
        ..e.roots.clone()
    };
    let p = Policy::default().resolve(&roots);
    assert!(p.can_write(&roots.home.join("work").join("proj").join("main.rs")));
    for rel in SECRETS.iter().filter(|rel| is_here(rel)) {
        assert!(!p.can_read(&roots.home.join(rel)), "read {rel}");
        assert!(!p.can_write(&roots.home.join(rel)), "write {rel}");
    }
}

/// Sandbox critic C1: what another program runs or reads as instructions is
/// not the sandbox's to change, even inside the workspace.
#[test]
fn protected_paths_in_a_writable_root_are_readable_but_not_writable() {
    let e = env();
    let p = Policy::default().resolve(&e.roots);
    let ws = &e.roots.workspace;
    for rel in [
        ".git/config",
        ".git/hooks/pre-commit",
        ".vscode/tasks.json",
        ".cargo/config.toml",
        "AGENTS.md",
        ".envrc",
        // Sandbox critic r2 CR1, M5: what redirects git, and hook managers.
        ".git/commondir",
        ".git/modules/sub/config",
        ".git/worktrees/w/commondir",
        ".husky/pre-commit",
        "lefthook.yml",
        // Blind audit 2026-12-28.
        ".claude/settings.json",
        ".mcp.json",
        ".cursor/mcp.json",
        "GEMINI.md",
        ".github/workflows/x.yml",
        ".devcontainer/devcontainer.json",
        "HEAD",
    ] {
        assert!(!p.can_write(&ws.join(rel)), "write {rel}");
        assert!(p.can_read(&ws.join(rel)), "read {rel}");
    }
    for data in [
        ".git/objects/ab",
        ".git/index",
        ".git/HEAD",
        ".git/MERGE_MSG",
        ".git/refs/heads/main",
        ".git/modules/sub/objects/ab",
        ".git/worktrees/w/HEAD",
    ] {
        assert!(p.can_write(&ws.join(data)), "data {data}");
    }
    assert!(p.can_write(&ws.join("src").join("AGENTS.md.txt")));
    assert!(p.protected().iter().any(|x| x.ends_with(".git")));
}

#[path = "policy_reads.rs"]
mod reads;

#[path = "policy_tricks.rs"]
mod tricks;

#[test]
fn config_adds_to_the_defaults_and_expands_the_tilde() {
    let e = env();
    let extra = e.roots.home.join("scratch");
    let policy = Policy {
        deny_read: vec!["~/.kube".into()],
        writable: vec![extra.clone()],
        allow_domains: vec!["pypi.org".into(), ".githubusercontent.com".into()],
        ..Policy::default()
    };
    let p = policy.resolve(&e.roots);
    assert!(!p.can_read(&e.roots.home.join(".kube").join("config")));
    assert!(
        !p.can_read(&e.roots.home.join(".ssh").join("id_ed25519")),
        "defaults still apply"
    );
    assert!(p.can_write(&extra.join("x")));
    assert!(p.allowlist().allows("pypi.org"));
    assert!(p.allowlist().allows("raw.githubusercontent.com"));
    assert!(!p.allowlist().allows("evil.test"));
}

#[test]
fn a_config_section_fills_in_what_it_leaves_out() {
    let empty: Policy = serde_yaml::from_str("{}").unwrap();
    assert_eq!(empty, Policy::default());
    assert_eq!(empty.owner_setting(), OwnerSetting::UseVm);

    let p: Policy = serde_yaml::from_str("vm: false\nallow_domains: [pypi.org]\n").unwrap();
    assert!(p.enabled && !p.vm);
    assert_eq!(p.allow_domains, ["pypi.org"]);
    assert_eq!(p.owner_setting(), OwnerSetting::PreferNative);
    // A key it doesn't know is refused, as everywhere in config.yaml: a
    // misspelt `deny_read` must not quietly drop the owner's rule (Task 6).
    assert!(serde_yaml::from_str::<Policy>("deny_reads: ['~/x']\n").is_err());

    let off: Policy = serde_yaml::from_str("enabled: false\nvm: false").unwrap();
    assert_eq!(
        off.owner_setting(),
        OwnerSetting::SandboxOff,
        "off beats the VM switch"
    );
}

/// The owner opened the folder that holds their projects.
#[test]
fn repositories_right_below_the_folder_are_guarded_too() {
    let dir = tempfile::tempdir().unwrap();
    for folder in ["shop/.git", "plain", "deep/er/.git"] {
        std::fs::create_dir_all(dir.path().join(folder)).unwrap();
    }
    let paths = crate::domain::defaults::protected_in(dir.path());
    let guarded = |rel: &str| paths.contains(&dir.path().join(rel));
    assert!(guarded(".git") && guarded("shop/.git"));
    assert!(!guarded("plain/.git") && !guarded("deep/er/.git"));
}
