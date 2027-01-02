//! The pure half of the Windows default tier: what the restricted process is
//! given, built without touching the OS so every platform can test it.

use crate::infra::env::{LOOPBACK, NO_EDITOR, passed};
use std::hash::{BuildHasher, RandomState};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What this tier cannot do, for the UI and the model (SPEC §H).
pub const NETWORK_CEILING: &str = "Network access is not enforced by the Windows native sandbox. \
    HTTP_PROXY, HTTPS_PROXY and ALL_PROXY point at Regent's allow-only proxy. A program that \
    ignores them can connect directly, including to local services. The separate-user full tier \
    is not available in this build. The VM tier requires a configured guest image.";

/// The no-admin tier's limits, stated in Settings and in the tool result
/// whenever it runs a command (owner, 2026-11-23; sandbox critic C4).
pub const NATIVE_LIMITS: &str = "This command ran in the no-admin Windows sandbox. It works as \
    your own Windows user, so it can't stop a program from reading what Windows keeps for you \
    in Credential Manager or protects with DPAPI. It doesn't enforce the network (see below). \
    Git configuration, hooks, editor settings and AGENTS.md in the workspace are put back \
    after a command. Changes can exist while it runs. Commands can write to the workspace, \
    their temporary folder and a persistent tool cache under Regent's sandbox-cache. \
    Protected file labels restrict reads. A separate desktop isolates screen access. \
    A command can empty the clipboard and end your other programs. \
    What a command starts ends with it: start a server and ask it in one command. \
    Git's Unix tools (sh, ls, grep) don't start. \
    Chat-platform sessions never use this tier.";

/// Caps on the whole process tree of one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobLimits {
    /// Committed memory of every process in the tree together.
    pub memory_mb: u64,
    /// Processes alive at once; one more fails to start.
    pub processes: u32,
}

impl Default for JobLimits {
    /// ponytail: fixed caps sized for a real build (cargo, npm); a config
    /// knob when someone hits them.
    fn default() -> Self {
        Self {
            memory_mb: 8192,
            processes: 256,
        }
    }
}

/// Groups turned deny-only in the sandbox token: Administrators; Hyper-V
/// Administrators, whose members may start a VM sharing any folder; and
/// INTERACTIVE, whose members may have Windows start a COM server. Windows
/// starts it with the owner's plain token, outside the job and on their
/// desktop, and Explorer's then ran any program (blind audit 2026-12-28).
pub const DISABLED_GROUPS: &[&str] = &["S-1-5-32-544", "S-1-5-32-578", "S-1-5-4"];

/// What Regent's own process wears while it runs sandboxes: a sandbox (Low)
/// may neither read it, write to it nor end it. Ending it kept a command's
/// change to a protected file (blind audit 2026-12-28).
pub const OWN_LABEL: &str = "S:(ML;;NWNRNX;;;ME)";

/// The token keeps Everyone alongside the synthetic restricting SID for
/// console and NUL access. It no longer keeps the logon SID.
pub const RESTRICTING_WELL_KNOWN: &[&str] = &["S-1-1-0"];

/// And the Administrators, without whom no build works (ADR-066): Windows lets
/// only them, the owner and itself write to a named pipe, through which Node,
/// Rust and .NET read the programs they start. The owner's programs let in the
/// owner and Windows, so they stay out of reach. What lets the Administrators
/// in closes itself to sandboxes: `screens.rs`, and `apart.rs` for files. Where
/// the screens can't be closed, the token goes without.
pub const BUILDS: &str = "S-1-5-32-544";

/// The folder of a sandbox's cache where Python finds [`PYTHON_FIRST`].
pub const PYTHON: &str = "python";
pub const PYTHON_FIRST: (&str, &str) = ("sitecustomize.py", include_str!("sitecustomize.py"));

/// Folders a Windows home has, made in the one a sandbox gets.
pub const ROAMING: &str = r"AppData\Roaming";
pub const LOCAL: &str = r"AppData\Local";

/// Labels, as SDDL. The sandbox runs at Low integrity: a writable root wears
/// Low while granted so it may write there, and a denied path wears Medium
/// with no-read-up, so the sandbox can't read it while the owner still can.
pub const WRITABLE_LABEL: &str = "S:(ML;OICI;NW;;;LW)";
pub const DENIED_DIR_LABEL: &str = "S:(ML;OICI;NWNR;;;ME)";
pub const DENIED_FILE_LABEL: &str = "S:(ML;;NWNR;;;ME)";
/// What every folder is without a label. Said aloud it holds inside a closed one.
pub const PROGRAM_DIR_LABEL: &str = "S:(ML;OICI;NW;;;ME)";
/// A Regent home, or a folder on the way into a session's area in one:
/// inherit-only, so what is in it can't be read but the folder lists.
pub const LISTABLE_DIR_LABEL: &str = "S:(ML;OICIIO;NWNR;;;ME)";
/// A protected file in a writable root: the sandbox may read it, never
/// write it in place (so a change shows as a new file ID).
pub const PROTECTED_FILE_LABEL: &str = "S:(ML;;NW;;;ME)";

/// The command's environment: the allowlisted names from the caller's
/// ([`passed`], shared with the macOS and Linux tiers), minus
/// anything that would break the block, plus the proxy, the turn temp dir as
/// `TEMP` and as the home (`USERPROFILE`, `HOME`: nothing home-relative of the
/// owner's leaks in, and tools have somewhere to write). `NO_PROXY` names
/// [`LOOPBACK`] and nothing else. Sorted without case, as CreateProcessW
/// expects.
///
/// Toolchains (sandbox critic r2 I5): rustup's home is the caller's
/// `RUSTUP_HOME`, else the real profile's `.rustup` if it `exists` (read
/// only; the rustup proxies come from the owner's `.cargo\bin` on `PATH`).
/// Cargo, pip and npm write to the workspace's `cache` ([`tool_cache`]).
pub fn sandbox_env(
    base: impl IntoIterator<Item = (String, String)>,
    proxy: SocketAddr,
    turn_tmp: &Path,
    cache: &Path,
    exists: impl Fn(&Path) -> bool,
) -> Vec<(String, String)> {
    let http = format!("http://{proxy}");
    let tmp = turn_tmp.display().to_string();
    let in_home = |folder: &str| turn_tmp.join(folder).display().to_string();
    let base: Vec<(String, String)> = base
        .into_iter()
        .filter(|(k, _)| !k.is_empty() && !k.contains('=') && !k.contains('\0'))
        .filter(|(_, v)| !v.contains('\0'))
        .collect();
    let var = |name: &str| base.iter().find(|(k, _)| k.eq_ignore_ascii_case(name));
    let profile_rustup = || {
        let rustup = Path::new(&var("USERPROFILE")?.1).join(".rustup");
        exists(&rustup).then(|| rustup.display().to_string())
    };
    let rustup = var("RUSTUP_HOME")
        .map(|(_, v)| v.clone())
        .or_else(profile_rustup);
    let in_cache = |tool: &str| cache.join(tool).display().to_string();
    let own = var("PYTHONPATH").map(|(_, v)| format!(";{v}"));
    let python = in_cache(PYTHON) + &own.unwrap_or_default();
    let mut env: Vec<(String, String)> =
        (base.iter()).filter(|(k, _)| passed(k)).cloned().collect();
    env.extend(
        [
            ("NO_PROXY", LOOPBACK.to_owned()),
            ("HTTP_PROXY", http.clone()),
            ("HTTPS_PROXY", http),
            ("ALL_PROXY", format!("socks5h://{proxy}")),
            ("NODE_USE_ENV_PROXY", "1".to_string()),
            ("TEMP", tmp.clone()),
            ("TMP", tmp.clone()),
            ("USERPROFILE", tmp.clone()),
            ("HOME", tmp),
            ("CARGO_HOME", in_cache("cargo")),
            ("PIP_CACHE_DIR", in_cache("pip")),
            ("npm_config_cache", in_cache("npm")),
            ("GOCACHE", in_cache("go")),
            ("UV_CACHE_DIR", in_cache("uv")),
            // Where a program keeps its settings. The owner's own folder can't
            // be written to, and `next build` stopped there.
            ("APPDATA", in_home(ROAMING)),
            ("PYTHONPATH", python),
            // Windows' own encryption refuses a restricted token, so git takes
            // the one it brings (`http.sslBackend`).
            ("GIT_CONFIG_COUNT", "1".to_owned()),
            ("GIT_CONFIG_KEY_0", "http.sslBackend".to_owned()),
            ("GIT_CONFIG_VALUE_0", "openssl".to_owned()),
            ("npm_config_update_notifier", "false".to_owned()),
            ("GIT_EDITOR", NO_EDITOR.to_owned()),
            ("GIT_TERMINAL_PROMPT", "0".to_owned()),
        ]
        .map(|(k, v)| (k.to_string(), v)),
    );
    env.extend(rustup.map(|v| ("RUSTUP_HOME".to_string(), v)));
    env.sort_by_key(|(k, _)| k.to_uppercase());
    env.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    env
}

/// `NAME=value` strings in UTF-16, each ended by a NUL, the block by one more.
pub fn env_block(env: &[(String, String)]) -> Vec<u16> {
    let mut block: Vec<u16> = env
        .iter()
        .flat_map(|(k, v)| format!("{k}={v}\0").encode_utf16().collect::<Vec<_>>())
        .collect();
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

/// `cmd.exe /C <command>`, cmd named by full path (no search of the current
/// folder) and the command verbatim, as the local backend passes it.
pub fn command_line(cmd_exe: &Path, command: &str) -> String {
    format!("\"{}\" /C {command}", cmd_exe.display())
}

/// Marks every SID this tier makes ("RGNT"), so leftovers can be found.
const SID_TAG: u32 = 0x5247_4E54;

/// A SID that names no account. Only tokens this tier makes carry it, so an
/// ACE left behind for it grants nothing to anyone.
pub fn synthetic_sid(seed: [u32; 3]) -> String {
    format!("S-1-5-21-{SID_TAG}-{}-{}-{}", seed[0], seed[1], seed[2])
}

/// FNV-1a from `basis`: the same in every build and process (std's hashers
/// are not).
pub fn stable_hash(text: &str, basis: u64) -> u64 {
    text.bytes().fold(basis ^ 0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Where a workspace's sandboxes keep cargo's, pip's and npm's caches
/// (sandbox critic r2 I5): in the Regent home, named by the workspace's
/// seed, so it outlives turns and sessions, stays out of the owner's repo
/// and is no other workspace's. Granted with the workspace.
pub fn tool_cache(regent_home: &Path, seed: [u32; 3]) -> PathBuf {
    let [a, b, c] = seed;
    let name = format!("{a:08x}{b:08x}{c:08x}");
    regent_home.join("sandbox-cache").join(name)
}

/// Unique, not secret: a restricting SID can only take access away. A
/// workspace's seed is one of these, drawn once and recorded in the grant
/// journal (`journal.rs`), so it is the same in every process.
pub fn fresh_seed() -> [u32; 3] {
    let state = RandomState::new();
    let a = state.hash_one((std::process::id(), SystemTime::now()));
    let b = state.hash_one(a);
    [a as u32, (a >> 32) as u32, b as u32]
}

#[cfg(test)]
#[path = "tests/spec_env.rs"]
mod env_tests;
#[cfg(test)]
#[path = "tests/spec.rs"]
mod tests;
