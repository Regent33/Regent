//! Windows says what is new in a folder and everything below it.

use super::sys::{Handle, wide};
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{JoinHandle, sleep};
use std::time::Duration;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ACTION_ADDED, FILE_ACTION_RENAMED_NEW_NAME, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME,
    FILE_NOTIFY_INFORMATION, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    ReadDirectoryChangesW,
};
use windows_sys::Win32::System::IO::CancelSynchronousIo;

/// Ends with this.
pub(super) struct Watch {
    over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Watch {
    /// `came` hears each file and folder that appears below `root`, or `None`
    /// when there were too many to name.
    pub fn start(root: &Path, came: impl Fn(Option<PathBuf>) + Send + 'static) -> io::Result<Self> {
        let name = wide(root);
        // SAFETY: a NUL-terminated name; `Handle` closes what was opened. Shared
        // in every way, so the folder can be renamed and deleted.
        let folder = Handle(unsafe {
            CreateFileW(
                name.as_ptr(),
                FILE_LIST_DIRECTORY,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS,
                std::ptr::null_mut(),
            )
        });
        if folder.0 == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let over = Arc::new(AtomicBool::new(false));
        let (stop, root) = (Arc::clone(&over), root.to_path_buf());
        let thread = std::thread::Builder::new().name("sandbox-watch".into());
        let thread = thread.spawn(move || {
            let mut buffer = vec![0u64; 8192];
            while !stop.load(Ordering::Acquire) {
                match next(&folder, &mut buffer) {
                    Ok(names) if names.is_empty() => came(None),
                    Ok(names) => names
                        .into_iter()
                        .flatten()
                        .for_each(|n| came(Some(root.join(n)))),
                    // Told to stop, or the folder is gone.
                    Err(_) => break,
                }
            }
        })?;
        Ok(Self {
            over,
            thread: Some(thread),
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Release);
        let Some(thread) = self.thread.take() else {
            return;
        };
        // The last holder can be the thread itself, in the middle of `came`.
        if thread.thread().id() == std::thread::current().id() {
            return;
        }
        // It may be on its way to the next wait: asked until it is over.
        while !thread.is_finished() {
            // SAFETY: the handle of a thread that hasn't been joined.
            unsafe { CancelSynchronousIo(thread.as_raw_handle()) };
            sleep(Duration::from_millis(1));
        }
    }
}

/// Waits for what happens next. Of each change: the name if something appeared.
/// Nothing at all: there were too many.
fn next(folder: &Handle, buffer: &mut [u64]) -> io::Result<Vec<Option<OsString>>> {
    let mut len = 0;
    // SAFETY: an open folder, and a buffer aligned and as long as it says.
    let read = unsafe {
        ReadDirectoryChangesW(
            folder.0,
            buffer.as_mut_ptr().cast(),
            size_of_val(buffer) as u32,
            1,
            FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME,
            &mut len,
            std::ptr::null_mut(),
            None,
        )
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    let (mut names, mut at) = (Vec::new(), 0usize);
    while at < len as usize {
        // SAFETY: Windows filled a chain of records inside the buffer, each
        // with its name behind it.
        let (record, name) = unsafe {
            let record = buffer
                .as_ptr()
                .cast::<u8>()
                .add(at)
                .cast::<FILE_NOTIFY_INFORMATION>();
            let units = (*record).FileNameLength as usize / 2;
            (
                &*record,
                std::slice::from_raw_parts((&raw const (*record).FileName).cast::<u16>(), units),
            )
        };
        let new = [FILE_ACTION_ADDED, FILE_ACTION_RENAMED_NEW_NAME].contains(&record.Action);
        names.push(new.then(|| OsString::from_wide(name)));
        match record.NextEntryOffset {
            0 => break,
            more => at += more as usize,
        }
    }
    Ok(names)
}
