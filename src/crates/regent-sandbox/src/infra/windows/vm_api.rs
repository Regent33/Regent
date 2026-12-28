//! The Host Compute Service API (`computecore.dll`), loaded on first use
//! rather than imported at load time: where Virtual Machine Platform is off
//! the DLL is missing, and Regent must still start (on the native tier).

use super::sys::wide;
use serde::Deserialize;
use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{GENERIC_ALL, HCS_E_OPERATION_TIMEOUT, LocalFree};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

type Op = *mut c_void;
type Sys = *mut c_void;
type Hr = i32;
type W = *const u16;

/// How long one HCS operation may take before it is reported as failed.
const OP_WAIT_MS: u32 = 120_000;

pub(super) struct Api {
    create_op: unsafe extern "system" fn(*const c_void, *const c_void) -> Op,
    close_op: unsafe extern "system" fn(Op),
    wait: unsafe extern "system" fn(Op, u32, *mut *mut u16) -> Hr,
    create: unsafe extern "system" fn(W, W, Op, *const c_void, *mut Sys) -> Hr,
    open: unsafe extern "system" fn(W, u32, *mut Sys) -> Hr,
    start: unsafe extern "system" fn(Sys, Op, W) -> Hr,
    terminate: unsafe extern "system" fn(Sys, Op, W) -> Hr,
    close: unsafe extern "system" fn(Sys),
    props: unsafe extern "system" fn(Sys, Op, W) -> Hr,
    enumerate: unsafe extern "system" fn(W, Op) -> Hr,
    grant: unsafe extern "system" fn(W, W) -> Hr,
    revoke: unsafe extern "system" fn(W, W) -> Hr,
}

/// A compute system as `HcsEnumerateComputeSystems` lists it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct Listed {
    pub id: String,
    #[serde(default)]
    pub owner: String,
}

/// The loaded API, or why it can't load (the DLL or an export is missing).
pub(super) fn api() -> Result<&'static Api, String> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(load).as_ref().map_err(Clone::clone)
}

// Each transmute's target is the `Api` field it fills, typed there.
#[allow(clippy::missing_transmute_annotations)]
fn load() -> Result<Api, String> {
    let name = wide("computecore.dll");
    // SAFETY: a NUL-terminated name, searched for in System32 only.
    let m = unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    if m.is_null() {
        return Err(format!("computecore.dll: {}", io::Error::last_os_error()));
    }
    macro_rules! f {
        ($name:literal) => {{
            // SAFETY: a NUL-terminated export name on a loaded module.
            let p = unsafe { GetProcAddress(m, concat!($name, "\0").as_ptr()) }
                .ok_or(concat!("computecore.dll has no ", $name))?;
            // SAFETY: the export has the signature computecore.h declares,
            // which the field's type repeats; the module is never unloaded.
            unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(p) }
        }};
    }
    Ok(Api {
        create_op: f!("HcsCreateOperation"),
        close_op: f!("HcsCloseOperation"),
        wait: f!("HcsWaitForOperationResult"),
        create: f!("HcsCreateComputeSystem"),
        open: f!("HcsOpenComputeSystem"),
        start: f!("HcsStartComputeSystem"),
        terminate: f!("HcsTerminateComputeSystem"),
        close: f!("HcsCloseComputeSystem"),
        props: f!("HcsGetComputeSystemProperties"),
        enumerate: f!("HcsEnumerateComputeSystems"),
        grant: f!("HcsGrantVmAccess"),
        revoke: f!("HcsRevokeVmAccess"),
    })
}

fn failed(what: &str, hr: Hr, doc: &str) -> io::Error {
    io::Error::other(
        format!("{what} failed (HRESULT {:#010x}) {doc}", hr as u32)
            .trim_end()
            .to_string(),
    )
}

impl Api {
    /// Runs one HCS operation to its end; its result document on success.
    fn call(&self, what: &str, f: impl FnOnce(Op) -> Hr) -> io::Result<String> {
        // SAFETY: no context or callback: the result is waited for below.
        let op = unsafe { (self.create_op)(null(), null()) };
        if op.is_null() {
            return Err(failed(what, -1, "(no operation)"));
        }
        let mut hr = f(op);
        let mut doc: *mut u16 = null_mut();
        if hr >= 0 {
            // SAFETY: a live operation; `doc` is LocalAlloced for us.
            hr = unsafe { (self.wait)(op, OP_WAIT_MS, &mut doc) };
        }
        let text = take(doc);
        // ponytail: an operation still pending after OP_WAIT_MS is leaked,
        // not closed (closing a pending one is not allowed).
        if hr != HCS_E_OPERATION_TIMEOUT {
            // SAFETY: the operation is done and closed once.
            unsafe { (self.close_op)(op) };
        }
        match hr {
            0.. => Ok(text),
            _ => Err(failed(what, hr, &text)),
        }
    }

    /// Every compute system this user can see.
    pub fn list(&self) -> io::Result<Vec<Listed>> {
        // SAFETY: no query means all; the operation is live.
        let doc = self.call("listing VMs", |op| unsafe { (self.enumerate)(null(), op) })?;
        serde_json::from_str(if doc.is_empty() { "[]" } else { &doc }).map_err(io::Error::other)
    }

    pub fn create(&'static self, id: &str, doc: &str) -> io::Result<System> {
        let (id, doc) = (wide(id), wide(doc));
        let mut h: Sys = null_mut();
        self.call("creating the VM", |op| {
            // SAFETY: NUL-terminated id and document; default security.
            unsafe { (self.create)(id.as_ptr(), doc.as_ptr(), op, null(), &mut h) }
        })?;
        Ok(System { api: self, h })
    }

    pub fn open(&'static self, id: &str) -> io::Result<System> {
        let id = wide(id);
        let mut h: Sys = null_mut();
        // SAFETY: a NUL-terminated id; `h` is closed by `System`.
        let hr = unsafe { (self.open)(id.as_ptr(), GENERIC_ALL, &mut h) };
        match hr {
            0.. => Ok(System { api: self, h }),
            _ => Err(failed("opening the VM", hr, "")),
        }
    }

    /// `HcsGrantVmAccess`: a Full-control ACE for the VM's own account.
    pub fn grant(&self, vm: &str, path: &Path) -> io::Result<()> {
        let (vm, p) = (wide(vm), wide(path));
        // SAFETY: two NUL-terminated strings.
        let hr = unsafe { (self.grant)(vm.as_ptr(), p.as_ptr()) };
        if hr < 0 {
            Err(failed("granting the VM access", hr, ""))
        } else {
            Ok(())
        }
    }

    /// `HcsRevokeVmAccess`: takes that ACE away again.
    pub fn revoke(&self, vm: &str, path: &Path) -> io::Result<()> {
        let (vm, p) = (wide(vm), wide(path));
        // SAFETY: two NUL-terminated strings.
        let hr = unsafe { (self.revoke)(vm.as_ptr(), p.as_ptr()) };
        if hr < 0 {
            Err(failed("revoking the VM's access", hr, ""))
        } else {
            Ok(())
        }
    }
}

/// A handle on one compute system. Dropping it closes the handle, which ends
/// the VM: every document sets `ShouldTerminateOnLastHandleClosed`.
pub(super) struct System {
    api: &'static Api,
    h: Sys,
}

// SAFETY: an HCS handle may be used from any thread.
unsafe impl Send for System {}
unsafe impl Sync for System {}

impl System {
    pub fn start(&self) -> io::Result<()> {
        // SAFETY: a live system handle; no options.
        self.api
            .call("starting the VM", |op| unsafe {
                (self.api.start)(self.h, op, null())
            })
            .map(drop)
    }

    pub fn terminate(&self) -> io::Result<()> {
        // SAFETY: as above.
        self.api
            .call("stopping the VM", |op| unsafe {
                (self.api.terminate)(self.h, op, null())
            })
            .map(drop)
    }

    /// The `RuntimeId` the VM's hvsocket listens under.
    pub fn runtime_id(&self) -> io::Result<String> {
        // SAFETY: a live system handle; no query means the basic properties.
        let doc = self.api.call("reading the VM", |op| unsafe {
            (self.api.props)(self.h, op, null())
        })?;
        let v: serde_json::Value = serde_json::from_str(&doc).map_err(io::Error::other)?;
        v["RuntimeId"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| io::Error::other(format!("no RuntimeId in {doc}")))
    }
}

impl Drop for System {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and closed once.
        unsafe { (self.api.close)(self.h) };
    }
}

/// A LocalAlloced UTF-16 string as text, freed.
fn take(p: *mut u16) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: a NUL-terminated string HCS allocated; freed once below.
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        LocalFree(p.cast());
        s
    }
}
