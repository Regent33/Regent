//! The Job Object one command runs in. Closing it, or `kill`, ends the whole
//! process tree, background children and grandchildren included; if Regent
//! itself dies, Windows closes the handle and the tree dies with it.

use super::spec::JobLimits;
use super::sys::{Handle, check};
use std::io;
use std::mem::ManuallyDrop;
use std::ptr::null;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_UILIMIT_DESKTOP,
    JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, JOB_OBJECT_UILIMIT_EXITWINDOWS,
    JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES, JOB_OBJECT_UILIMIT_READCLIPBOARD,
    JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, JOB_OBJECT_UILIMIT_WRITECLIPBOARD,
    JOBOBJECT_BASIC_UI_RESTRICTIONS, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject,
};

pub(super) struct Job(Handle);

impl Job {
    /// Only a way to end a process tree (`KillTree`).
    pub fn without_limits() -> io::Result<Self> {
        // SAFETY: an unnamed job with default security.
        let job = Handle(unsafe { CreateJobObjectW(null(), null()) });
        if job.0.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Job(job))
    }

    pub fn new(limits: JobLimits) -> io::Result<Self> {
        let job = Self::without_limits()?;
        // SAFETY: an all-zero limit struct is valid; we set what we use.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        let basic = &mut info.BasicLimitInformation;
        // A crash must not wait on an error dialog nobody sees.
        basic.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_JOB_MEMORY
            | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        basic.ActiveProcessLimit = limits.processes;
        info.JobMemoryLimit = usize::try_from(limits.memory_mb << 20).unwrap_or(usize::MAX);
        // SAFETY: the struct matches the class and its size.
        check(unsafe {
            SetInformationJobObject(
                job.0.0,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        })?;
        // Sandbox critic I5: no clipboard either way, no handles to the
        // owner's windows, no global atoms, desktops, display or system
        // settings, no logging off.
        let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: JOB_OBJECT_UILIMIT_READCLIPBOARD
                | JOB_OBJECT_UILIMIT_WRITECLIPBOARD
                | JOB_OBJECT_UILIMIT_HANDLES
                | JOB_OBJECT_UILIMIT_GLOBALATOMS
                | JOB_OBJECT_UILIMIT_DESKTOP
                | JOB_OBJECT_UILIMIT_DISPLAYSETTINGS
                | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
                | JOB_OBJECT_UILIMIT_EXITWINDOWS,
        };
        // SAFETY: the struct matches the class and its size.
        check(unsafe {
            SetInformationJobObject(
                job.0.0,
                JobObjectBasicUIRestrictions,
                (&raw const ui).cast(),
                size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>() as u32,
            )
        })?;
        Ok(job)
    }

    pub fn assign(&self, process: HANDLE) -> io::Result<()> {
        // SAFETY: both handles are live.
        check(unsafe { AssignProcessToJobObject(self.0.0, process) })
    }

    /// Ends every process in the job. Harmless when it is already empty.
    pub fn kill(&self) {
        // SAFETY: a live job handle.
        unsafe { TerminateJobObject(self.0.0, 1) };
    }

    /// Lets go of a job [`Job::without_limits`] without ending what is in it.
    pub fn leave(self) {
        let job = ManuallyDrop::new(self);
        // SAFETY: ours, and closed once: `ManuallyDrop` keeps `Drop` away.
        unsafe { CloseHandle(job.0.0) };
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.kill();
    }
}
