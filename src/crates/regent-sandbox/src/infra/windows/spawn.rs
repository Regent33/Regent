//! Starting one command under the sandbox token inside its Job, and
//! collecting what it prints.

use super::job::Job;
use super::sys::{Handle, check, wide};
use crate::domain::run::CommandOutput;
use crate::infra::output::Kept;
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::io::FromRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    GENERIC_READ, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES,
    STARTUPINFOEXW, TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
};

pub(super) struct Child {
    process: Handle,
    stdout: File,
    stderr: File,
}

/// Starts `line` suspended, puts it in `job`, then lets it run. The child
/// inherits exactly its three standard handles, nothing else Regent holds.
pub(super) fn spawn(
    token: &Handle,
    job: &Job,
    app: &Path,
    line: &str,
    env: &[u16],
    cwd: &Path,
    desktop: &[u16],
) -> io::Result<Child> {
    let (out_r, out_w) = pipe()?;
    let (err_r, err_w) = pipe()?;
    let null_in = open_nul()?;
    let inherit = [null_in.0, out_w.0, err_w.0];
    for h in inherit {
        // SAFETY: live handles we own.
        check(unsafe { SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) })?;
    }
    let mut attrs = HandleList::new(&inherit)?;
    // SAFETY: an all-zero STARTUPINFOEXW is valid; we fill what we use.
    let mut si: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    (si.StartupInfo.hStdInput, si.StartupInfo.hStdOutput) = (null_in.0, out_w.0);
    si.StartupInfo.hStdError = err_w.0;
    si.lpAttributeList = attrs.ptr();
    // The sandbox's own desktop; CreateProcess only reads the name.
    si.StartupInfo.lpDesktop = desktop.as_ptr().cast_mut();
    let (app, mut line, cwd) = (wide(app), wide(line), wide(cwd));
    let flags = CREATE_SUSPENDED
        | CREATE_UNICODE_ENVIRONMENT
        | CREATE_NO_WINDOW
        | EXTENDED_STARTUPINFO_PRESENT;
    // SAFETY: an all-zero PROCESS_INFORMATION is valid output space.
    let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: every buffer is NUL-terminated and outlives the call; `inherit`
    // (named by the attribute list) is still alive.
    check(unsafe {
        CreateProcessAsUserW(
            token.0,
            app.as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            flags,
            env.as_ptr().cast(),
            cwd.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        )
    })?;
    let (process, thread) = (Handle(pi.hProcess), Handle(pi.hThread));
    if let Err(e) = job.assign(process.0) {
        // SAFETY: it never ran: it is still suspended.
        unsafe { TerminateProcess(process.0, 1) };
        return Err(e);
    }
    // SAFETY: the suspended main thread of the process we just made.
    if unsafe { ResumeThread(thread.0) } == u32::MAX {
        return Err(io::Error::last_os_error());
    }
    // The child's ends close here, so the reads below end with the tree.
    Ok(Child {
        process,
        stdout: file(out_r),
        stderr: file(err_r),
    })
}

/// Waits for the command, then ends the rest of its tree (background
/// children, a grandchild still holding the pipes) and returns the output.
pub(super) fn wait(child: Child, job: &Job, timeout: Duration) -> io::Result<CommandOutput> {
    let Child {
        process,
        stdout,
        stderr,
    } = child;
    let (out, err) = (drain(stdout), drain(stderr));
    // Below u32::MAX, which would mean "forever".
    let ms = u32::try_from(timeout.as_millis())
        .unwrap_or(u32::MAX)
        .min(u32::MAX - 1);
    // SAFETY: a live process handle.
    let (code, timed_out) = match unsafe { WaitForSingleObject(process.0, ms) } {
        WAIT_OBJECT_0 => {
            let mut code = 0u32;
            // SAFETY: the process has exited; its code is final.
            check(unsafe { GetExitCodeProcess(process.0, &mut code) })?;
            (Some(code as i32), false)
        }
        WAIT_TIMEOUT => (None, true),
        _ => return Err(io::Error::last_os_error()),
    };
    job.kill();
    Ok(CommandOutput {
        code,
        stdout: out.join().unwrap_or_default(),
        stderr: err.join().unwrap_or_default(),
        timed_out,
    })
}

fn drain(mut f: File) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let (mut kept, mut chunk) = (Kept::default(), vec![0u8; 64 * 1024]);
        while let Ok(n @ 1..) = f.read(&mut chunk) {
            kept.add(&chunk[..n]);
        }
        kept.all()
    })
}

/// Not inheritable until `spawn` marks the child's end, just before start.
fn pipe() -> io::Result<(Handle, Handle)> {
    let (mut r, mut w) = (null_mut(), null_mut());
    // SAFETY: out-pointers are valid; default security, default size.
    check(unsafe { CreatePipe(&mut r, &mut w, null(), 0) })?;
    Ok((Handle(r), Handle(w)))
}

fn open_nul() -> io::Result<Handle> {
    let name = wide("NUL");
    // SAFETY: a NUL-terminated name; default security.
    let h = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };
    let h = Handle(h);
    if h.0.is_null() || h.0 == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(h)
}

fn file(h: Handle) -> File {
    // SAFETY: we own the pipe handle and hand it to the File.
    unsafe { File::from_raw_handle(h.into_raw()) }
}

/// A `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`: the only handles a child inherits.
/// It points at the caller's array, which must outlive `CreateProcess`.
struct HandleList(Vec<usize>);

impl HandleList {
    fn new(handles: &[HANDLE]) -> io::Result<Self> {
        let mut size = 0usize;
        // SAFETY: a sizing call; it fails and reports the size.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        let mut buf = vec![0usize; size.div_ceil(size_of::<usize>())];
        // SAFETY: the buffer is at least `size` bytes, pointer-aligned.
        check(unsafe {
            InitializeProcThreadAttributeList(buf.as_mut_ptr().cast(), 1, 0, &mut size)
        })?;
        let mut list = Self(buf); // initialised: Drop deletes it from here on
        // SAFETY: `handles` outlives the list's use (see the type's docs).
        check(unsafe {
            UpdateProcThreadAttribute(
                list.ptr(),
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null(),
            )
        })?;
        Ok(list)
    }

    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }
}

impl Drop for HandleList {
    fn drop(&mut self) {
        // SAFETY: only built after a successful initialise.
        unsafe { DeleteProcThreadAttributeList(self.ptr()) };
    }
}
