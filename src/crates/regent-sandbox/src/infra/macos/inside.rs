//! Which programs run inside one sandbox, and ending them: also those that began
//! a session of their own, which a process group doesn't reach.
//!
//! macOS is asked itself. A command's profile lets it look up a made-up name of a
//! service, its mark, and no other name of that kind. So a program that may look
//! up the one and not the other is inside, however it was started and whatever
//! it did to its name or its variables. Nobody else's program can be taken for one.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::OnceLock;
use std::time::Duration;

/// A name that no profile has.
const NOBODYS: &CStr = c"regent.sandbox.none";

/// `SANDBOX_FILTER_GLOBAL_NAME` in WebKit's `SandboxSPI.h`.
const GLOBAL_NAME: c_int = 2;

/// `sandbox_check` in the same header: 0 when `pid` may do it, 1 when not.
type Check = unsafe extern "C" fn(c_int, *const c_char, c_int, ...) -> c_int;

/// Asks about one program, without a line in the system's log for each no.
struct Kernel {
    check: Check,
    kind: c_int,
}

/// Looked up while Regent runs, as it is in none of Apple's public headers: on a
/// macOS without it, Regent still has to start.
fn kernel() -> Option<&'static Kernel> {
    static FOUND: OnceLock<Option<Kernel>> = OnceLock::new();
    let find = |name: &CStr| {
        // SAFETY: a lookup by name in what this process has loaded.
        unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) }
    };
    let look = || {
        let (check, quiet) = (find(c"sandbox_check"), find(c"SANDBOX_CHECK_NO_REPORT"));
        if check.is_null() {
            tracing::warn!("sandbox: this macOS can't say which programs are in it");
            return None;
        }
        // SAFETY: the function has this signature since macOS 10.7, and the
        // other is a constant of the size of an `int`.
        unsafe {
            Some(Kernel {
                check: std::mem::transmute::<*mut c_void, Check>(check),
                kind: GLOBAL_NAME | quiet.cast::<c_int>().as_ref().copied().unwrap_or(0),
            })
        }
    };
    FOUND.get_or_init(look).as_ref()
}

impl Kernel {
    fn is_inside(&self, pid: c_int, mark: &CStr) -> bool {
        // SAFETY: both names end with a NUL and outlive the call.
        let answer = |name: &CStr| unsafe {
            (self.check)(pid, c"mach-lookup".as_ptr(), self.kind, name.as_ptr())
        };
        answer(mark) == 0 && answer(NOBODYS) == 1
    }
}

/// Every program's number.
fn everyone() -> Vec<c_int> {
    let mut ids = vec![0; 4096];
    loop {
        let size = c_int::try_from(size_of_val(&ids[..])).unwrap_or(c_int::MAX);
        // SAFETY: the size is that of `ids`.
        let found = unsafe { libc::proc_listallpids(ids.as_mut_ptr().cast(), size) };
        let found = usize::try_from(found).unwrap_or(0);
        if found < ids.len() {
            ids.truncate(found);
            return ids;
        }
        ids = vec![0; ids.len() * 2];
    }
}

/// Ends every program in the sandbox with this mark. Returns when none is left.
pub(super) fn end(mark: &str) {
    let (Some(kernel), Ok(name)) = (kernel(), CString::new(mark)) else {
        return;
    };
    // Again, until a look finds none: one may just have started another.
    for _ in 0..100 {
        let mut found = false;
        for pid in everyone().into_iter().filter(|pid| *pid > 1) {
            if kernel.is_inside(pid, &name) {
                found = true;
                // SAFETY: a plain syscall, for the program just looked at.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
        if !found {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    tracing::error!(
        mark,
        "sandbox: programs of an ended command are still there"
    );
}
