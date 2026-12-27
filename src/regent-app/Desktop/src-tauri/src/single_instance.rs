//! One Windows app per interactive session, including development builds.
//! An auto-reset event remembers a second launch even during cold startup.
use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use tauri::{AppHandle, Manager};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(attrs: *const u8, manual: i32, set: i32, name: *const u16) -> isize;
    fn SetEvent(event: isize) -> i32;
    fn WaitForSingleObject(event: *mut c_void, millis: u32) -> u32;
}

const ALREADY_EXISTS: i32 = 183;

pub struct Primary(OwnedHandle, AtomicBool);

// The window owns activation only until it is destroyed. The old process
// may still be flushing completed work when the owner opens Regent again.
pub struct Listener(Weak<Primary>);

impl Listener {
    pub fn stop(&self) {
        if let Some(event) = self.0.upgrade() {
            event.1.store(true, Ordering::Release);
            // SAFETY: the strong reference keeps the event live through SetEvent.
            unsafe { SetEvent(event.0.as_raw_handle() as isize) };
        }
    }
}

pub fn acquire() -> io::Result<Option<Primary>> {
    open(r"Local\Regent.Desktop.Activate.v1")
}

fn open(name: &str) -> io::Result<Option<Primary>> {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: the name is NUL terminated and kept alive for this call.
    let raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) as *mut c_void };
    let status = io::Error::last_os_error();
    if raw.is_null() {
        return Err(status);
    }
    // SAFETY: CreateEventW returned a new, non-null handle owned by us.
    let event = unsafe { OwnedHandle::from_raw_handle(raw) };
    if status.raw_os_error() != Some(ALREADY_EXISTS) {
        return Ok(Some(Primary(event, AtomicBool::new(false))));
    }
    // SAFETY: event is still open and belongs to this launch.
    if unsafe { SetEvent(event.as_raw_handle() as isize) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(None)
}

impl Primary {
    fn signalled(&self, timeout: u32) -> bool {
        // SAFETY: this shared borrow holds the event open throughout the wait.
        unsafe { WaitForSingleObject(self.0.as_raw_handle(), timeout) == 0 }
    }

    pub fn listen(self, app: AppHandle) -> io::Result<()> {
        let handle = app.clone();
        let listener = self.start(move || {
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        })?;
        app.manage(listener);
        Ok(())
    }

    fn start(self, activate: impl Fn() + Send + 'static) -> io::Result<Listener> {
        let event = Arc::new(self);
        let stop = Listener(Arc::downgrade(&event));
        std::thread::Builder::new()
            .name("regent-activation".into())
            .spawn(move || {
                while event.signalled(u32::MAX) && !event.1.load(Ordering::Acquire) {
                    activate();
                }
            })?;
        Ok(stop)
    }
}

#[test]
fn a_second_launch_wakes_the_first_even_before_it_listens() {
    let name = format!(r"Local\Regent.Test.Activate.{}", std::process::id());
    let first = open(&name).unwrap().unwrap();
    assert!(!first.signalled(0));
    assert!(open(&name).unwrap().is_none());
    assert!(first.signalled(0));
    assert!(!first.signalled(0));
    drop(first);
    assert!(open(&name).unwrap().is_some());
}

#[test]
fn closed_window_stops_claiming_launches_before_process_exit() {
    let name = format!(r"Local\Regent.Test.Close.{}", std::process::id());
    let (tx, rx) = std::sync::mpsc::channel();
    let primary = open(&name).unwrap().unwrap();
    let listener = primary.start(move || tx.send(()).unwrap()).unwrap();
    assert!(open(&name).unwrap().is_none());
    rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap();
    listener.stop();
    assert!(matches!(
        rx.recv_timeout(std::time::Duration::from_secs(3)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
    ));
    assert!(open(&name).unwrap().is_some());
}
