//! Fixtures for the live Windows tests: a throwaway home under %TEMP% with a
//! stand-in secret, never the owner's real folders.

use regent_sandbox::{CommandOutput, Policy, Restricted, Roots, Wrap};
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::TempDir;
use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, WAIT_OBJECT_0};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GROUP_SECURITY_INFORMATION, LABEL_SECURITY_INFORMATION,
    OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
};
use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

pub const PROXY: &str = "127.0.0.1:9";
pub const SECRET: &str = "REGENT_STAND_IN_SECRET=do-not-leak";

/// Field order is drop order's reverse: tests hold the sandbox in a later
/// local, so its grants are revoked before the folders are deleted.
pub struct Fixture {
    _dir: TempDir,
    pub roots: Roots,
    pub outside: PathBuf,
    pub notes: PathBuf,
}

/// A home with `$REGENT_HOME/.env`, a chat-style workspace inside the Regent
/// home, a turn temp dir, and a folder outside all of it.
pub fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let roots = roots_at(dir.path());
    let outside = dir.path().join("outside");
    for d in [&roots.workspace, &roots.turn_tmp, &outside] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(roots.regent_home.join(".env"), SECRET).unwrap();
    fs::write(roots.workspace.join("main.rs"), "fn main() {}").unwrap();
    let notes = roots.home.join("notes.txt");
    fs::write(&notes, "plain notes").unwrap();
    Fixture {
        _dir: dir,
        roots,
        outside,
        notes,
    }
}

/// The fixture's folders under `dir` (another process can rebuild them).
pub fn roots_at(dir: &Path) -> Roots {
    let home = dir.join("home");
    let regent_home = home.join(".regent");
    Roots {
        workspace: regent_home.join("workspaces").join("s1"),
        turn_tmp: dir.join("turn"),
        regent_home,
        home,
    }
}

impl Fixture {
    pub fn dir(&self) -> &Path {
        self._dir.path()
    }
}

pub fn proxy() -> SocketAddr {
    PROXY.parse().unwrap()
}

pub fn sandbox(f: &Fixture, env: Vec<(String, String)>) -> Restricted {
    let policy = Policy::default().resolve(&f.roots);
    Restricted::new(&policy, proxy(), env).unwrap()
}

/// Builds and drops one sandbox, so the permanent labels (every Regent home,
/// the secrets) exist: what a released workspace goes back to.
pub fn settled(f: &Fixture) {
    drop(sandbox(f, host_env()));
}

pub fn host_env() -> Vec<(String, String)> {
    std::env::vars().collect()
}

/// Patient: the first PowerShell on GitHub's fresh Windows took 32 to 50 seconds.
pub async fn run(sb: &Restricted, f: &Fixture, cmd: &str) -> CommandOutput {
    sb.run(cmd, &f.roots.workspace, Duration::from_secs(180))
        .await
        .unwrap()
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// cmd starts PowerShell in the background, waits for its PID file, exits.
pub const GRANDCHILD: &str = r#"start "" /b powershell -NoProfile -NonInteractive -Command "Set-Content -Path pid.txt -Value $PID; Start-Sleep 600" & for /L %i in (1,1,170) do @if not exist pid.txt ping -n 2 127.0.0.1 >nul"#;

/// The grandchild's PID, once `pid.txt` holds one.
pub fn grandchild_pid(f: &Fixture) -> Option<u32> {
    let raw = fs::read_to_string(f.roots.workspace.join("pid.txt")).ok()?;
    raw.trim().parse().ok()
}

/// Polls until the grandchild has written its PID.
pub async fn grandchild_started(f: &Fixture) -> u32 {
    loop {
        if let Some(pid) = grandchild_pid(f) {
            return pid;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Owner, group, DACL and integrity label, as SDDL.
pub fn sddl(path: &Path) -> String {
    let wide: Vec<u16> = path.as_os_str().encode_wide_nul();
    let info = OWNER_SECURITY_INFORMATION
        | GROUP_SECURITY_INFORMATION
        | DACL_SECURITY_INFORMATION
        | LABEL_SECURITY_INFORMATION;
    use std::ptr::null_mut;
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    let mut out: *mut u16 = null_mut();
    let mut len = 0u32;
    // SAFETY: out-pointers are valid; both buffers are freed with LocalFree.
    unsafe {
        let rc = GetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            info,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut sd,
        );
        assert_eq!(rc, 0, "GetNamedSecurityInfoW {}", path.display());
        let ok = ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd,
            SDDL_REVISION_1,
            info,
            &mut out,
            &mut len,
        );
        assert_ne!(ok, 0);
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(out, len as usize));
        LocalFree(out.cast());
        LocalFree(sd);
        s.trim_end_matches('\0').to_string()
    }
}

/// The SDDL with an empty label section dropped. Removing a label leaves an
/// empty `S:` behind (removing the SACL itself needs SeSecurityPrivilege,
/// that is admin), and it grants exactly what no label does. On a second drive
/// the owner first gets the right to set a label on what is theirs (`security.rs`):
/// that one stays.
pub fn access(sddl: &str) -> String {
    let sddl = match sddl.find("S:") {
        Some(i) if !sddl[i..].contains("(ML") => &sddl[..i],
        _ => sddl,
    };
    // Each piece ends before the next entry, so the first is what stands in
    // front of them all.
    let pieces = sddl.split('(').enumerate();
    pieces
        .filter(|(_, piece)| !piece.contains(";WO;;;"))
        .map(|(n, piece)| {
            if n == 0 {
                piece.into()
            } else {
                format!("({piece}")
            }
        })
        .collect()
}

/// Whether process `pid` has ended (or ends within `wait`).
pub fn gone(pid: u32, wait: Duration) -> bool {
    const SYNCHRONIZE: u32 = 0x0010_0000;
    // SAFETY: plain handle use; closed below.
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return true;
        }
        let done = WaitForSingleObject(h, wait.as_millis() as u32) == WAIT_OBJECT_0;
        CloseHandle(h);
        done
    }
}

trait WideNul {
    fn encode_wide_nul(&self) -> Vec<u16>;
}

impl WideNul for std::ffi::OsStr {
    fn encode_wide_nul(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().chain([0]).collect()
    }
}
