//! Fixtures for the VM tier's live tests: a throwaway Regent home under
//! %TEMP% holding a copy of the test image, a workspace, a turn temp dir and
//! a stand-in secret. Never the owner's real folders.

use regent_sandbox::{Allowlist, CommandOutput, HcsHost, Proxy, VmSession, VmSpec};
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::time::Duration;
use tempfile::TempDir;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};
use windows_sys::Win32::System::HostComputeSystem::{
    HcsCloseOperation, HcsCreateOperation, HcsEnumerateComputeSystems, HcsWaitForOperationResult,
};

pub const SECRET: &str = "REGENT_STAND_IN_SECRET=do-not-leak";

/// Where the test image lives: `REGENT_VM_TEST_IMAGE` (a folder with
/// `kernel` and `initrd.img`; built in the scratch dir, never committed).
pub fn image_dir() -> PathBuf {
    PathBuf::from(std::env::var("REGENT_VM_TEST_IMAGE").expect("set REGENT_VM_TEST_IMAGE"))
}

pub struct Fixture {
    pub dir: TempDir,
    pub home: PathBuf,
    pub ws: PathBuf,
    pub tmp: PathBuf,
}

impl Fixture {
    pub fn spec(&self) -> VmSpec {
        VmSpec {
            workspace: self.ws.clone(),
            memory_mb: 512,
            cpus: 2,
            workspace_read_only: false,
        }
    }

    /// The image files, the share roots and everything in the workspace.
    pub fn watched(&self) -> Vec<PathBuf> {
        let image = self.home.join("sandbox").join("vm").join("image");
        let mut all = vec![
            image.join("kernel"),
            image.join("initrd.img"),
            self.tmp.clone(),
        ];
        all.extend(tree(&self.ws));
        all
    }
}

pub fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let (home, ws, tmp) = (
        dir.path().join("home"),
        dir.path().join("ws"),
        dir.path().join("tmp"),
    );
    for d in [&home, &ws.join("src"), &tmp] {
        fs::create_dir_all(d).unwrap();
    }
    HcsHost::setup(&home, &image_dir()).unwrap();
    fs::write(home.join(".env"), SECRET).unwrap();
    fs::write(ws.join("src").join("main.rs"), "fn main() {}").unwrap();
    Fixture { dir, home, ws, tmp }
}

pub async fn proxy(allow: &[&str]) -> Proxy {
    Proxy::start(Allowlist::new(allow)).await.unwrap()
}

pub fn host(f: &Fixture, proxy: &Proxy) -> HcsHost {
    HcsHost::new(&f.home, proxy.addr())
}

pub async fn run(s: &dyn VmSession, cmd: &str) -> CommandOutput {
    s.run(cmd, "/work", Duration::from_secs(30)).await.unwrap()
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `root` and everything under it.
pub fn tree(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.to_path_buf()];
    if root.is_dir() {
        for e in fs::read_dir(root).unwrap() {
            out.extend(tree(&e.unwrap().path()));
        }
    }
    out
}

/// The ACEs on `path` that name a VM (`S-1-5-83-...`, NT VIRTUAL MACHINE) or
/// the VM capability (`S-1-15-3-1024-...`).
pub fn vm_aces(path: &Path) -> Vec<String> {
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    let (mut out, mut len) = (null_mut::<u16>(), 0u32);
    let info = DACL_SECURITY_INFORMATION;
    // SAFETY: valid out-pointers; both buffers are freed with LocalFree.
    let sddl = unsafe {
        let rc = GetNamedSecurityInfoW(
            w.as_ptr(),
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
        s
    };
    sddl.split('(')
        .filter(|a| a.contains("S-1-5-83-") || a.contains("S-1-15-3-1024-"))
        .map(|a| a.trim_end_matches(')').to_string())
        .collect()
}

/// Every VM ACE left on `paths`, by path.
pub fn leftover_aces(paths: &[PathBuf]) -> Vec<(PathBuf, Vec<String>)> {
    paths
        .iter()
        .filter(|p| p.exists())
        .map(|p| (p.clone(), vm_aces(p)))
        .filter(|(_, a)| !a.is_empty())
        .collect()
}

/// The ids of every compute system this user can see.
pub fn compute_systems() -> String {
    // SAFETY: a fresh operation, waited on, its result freed and closed.
    unsafe {
        let op = HcsCreateOperation(null_mut(), None);
        let hr = HcsEnumerateComputeSystems(null_mut(), op);
        assert!(hr >= 0, "{hr:#x}");
        let mut doc = null_mut();
        let hr = HcsWaitForOperationResult(op, 30_000, &mut doc);
        assert!(hr >= 0, "{hr:#x}");
        let len = (0..).take_while(|&i| *doc.add(i) != 0).count();
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(doc, len));
        LocalFree(doc.cast());
        HcsCloseOperation(op);
        s
    }
}

/// Process name, id and working set of every `vmmem` and `vmwp` (they refuse
/// `OpenProcess`, so they are read from the system list, as `Get-Process` does).
pub fn vm_processes() -> Vec<(String, u32, u64)> {
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command"])
        .arg("Get-Process vmmem,vmwp -ErrorAction SilentlyContinue | % { \"$($_.ProcessName) $($_.Id) $($_.WorkingSet64)\" }")
        .output()
        .unwrap();
    text(&out.stdout)
        .lines()
        .filter_map(|l| {
            let mut p = l.split_whitespace();
            Some((
                p.next()?.to_string(),
                p.next()?.parse().ok()?,
                p.next()?.parse().ok()?,
            ))
        })
        .collect()
}

/// `NT VIRTUAL MACHINE\<id>` as a SID: the GUID's 16 bytes as four
/// little-endian numbers.
pub fn vm_sid(id: &str) -> String {
    let hex: String = id.chars().filter(|c| *c != '-').collect();
    let n = |a: usize, b: usize| u64::from_str_radix(&hex[a..b], 16).unwrap();
    let d4: Vec<u8> = (16..32).step_by(2).map(|i| n(i, i + 2) as u8).collect();
    let le = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap());
    let (s1, s2) = (n(0, 8), n(8, 12) | (n(12, 16) << 16));
    format!("S-1-5-83-1-{s1}-{s2}-{}-{}", le(&d4[..4]), le(&d4[4..]))
}
