//! The host end of a guest's frame channel: an `AF_HYPERV` stream socket,
//! bound to one VM's id and the hvsocket service of vsock port 5000. The
//! VM's document lets only SYSTEM and the owner bind or dial that service.

use std::io;
use std::ptr::null_mut;
use std::sync::Once;
use std::time::Duration;
use windows_sys::Win32::Networking::WinSock::{
    AF_HYPERV, FD_SET, INVALID_SOCKET, SD_BOTH, SOCK_STREAM, SOCKADDR, SOCKET, TIMEVAL, WSADATA,
    WSAGetLastError, WSAStartup, accept, bind, closesocket, listen, recv, select, send, shutdown,
    socket,
};
use windows_sys::Win32::System::Hypervisor::{HV_PROTOCOL_RAW, SOCKADDR_HV};
use windows_sys::core::GUID;

pub(super) struct HvSocket(SOCKET);

// SAFETY: a socket is a process-wide handle; Winsock allows one thread to
// send while another receives.
unsafe impl Send for HvSocket {}
unsafe impl Sync for HvSocket {}

/// A GUID's text (`xxxxxxxx-xxxx-...`) as the number `GUID::from_u128` takes.
pub(super) fn guid(text: &str) -> io::Result<GUID> {
    let hex: String = text.chars().filter(|c| *c != '-').collect();
    match (hex.len(), u128::from_str_radix(&hex, 16)) {
        (32, Ok(n)) => Ok(GUID::from_u128(n)),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("not a GUID: {text}"),
        )),
    }
}

impl HvSocket {
    /// Listens for VM `vm` dialling `service`.
    pub fn listen(vm: GUID, service: GUID) -> io::Result<Self> {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            // SAFETY: zeroed out-struct; Winsock 2.2, never cleaned up.
            let mut data: WSADATA = unsafe { std::mem::zeroed() };
            unsafe { WSAStartup(0x0202, &mut data) };
        });
        // SAFETY: plain socket creation, owned by `Self` from here.
        let s = Self(unsafe { socket(AF_HYPERV.into(), SOCK_STREAM, HV_PROTOCOL_RAW as i32) });
        if s.0 == INVALID_SOCKET {
            return Err(last());
        }
        let addr = SOCKADDR_HV {
            Family: AF_HYPERV,
            Reserved: 0,
            VmId: vm,
            ServiceId: service,
        };
        let len = size_of::<SOCKADDR_HV>() as i32;
        // SAFETY: a live socket and an address of the stated length.
        if unsafe { bind(s.0, (&addr as *const SOCKADDR_HV).cast::<SOCKADDR>(), len) } != 0
            || unsafe { listen(s.0, 1) } != 0
        {
            return Err(last());
        }
        Ok(s)
    }

    /// The first connection within `wait`, else `TimedOut`.
    pub fn accept(&self, wait: Duration) -> io::Result<Self> {
        let mut set = FD_SET {
            fd_count: 1,
            fd_array: [0; 64],
        };
        set.fd_array[0] = self.0;
        let tv = TIMEVAL {
            tv_sec: wait.as_secs() as i32,
            tv_usec: wait.subsec_micros() as i32,
        };
        // SAFETY: a valid set and timeout for the call.
        match unsafe { select(0, &mut set, null_mut(), null_mut(), &tv) } {
            0 => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the guest never dialled in",
                ));
            }
            n if n < 0 => return Err(last()),
            _ => {}
        }
        // SAFETY: a listening socket with a connection waiting.
        let c = Self(unsafe { accept(self.0, null_mut(), null_mut()) });
        if c.0 == INVALID_SOCKET {
            return Err(last());
        }
        Ok(c)
    }

    /// Ends both directions: a blocked reader returns.
    pub fn shutdown(&self) {
        // SAFETY: a live socket.
        unsafe { shutdown(self.0, SD_BOTH) };
    }
}

impl io::Read for &HvSocket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let len = buf.len().min(i32::MAX as usize) as i32;
        // SAFETY: the buffer is valid for `len` bytes.
        match unsafe { recv(self.0, buf.as_mut_ptr(), len, 0) } {
            n if n < 0 => Err(last()),
            n => Ok(n as usize),
        }
    }
}

impl io::Write for &HvSocket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let len = buf.len().min(i32::MAX as usize) as i32;
        // SAFETY: the buffer is valid for `len` bytes.
        match unsafe { send(self.0, buf.as_ptr(), len, 0) } {
            n if n < 0 => Err(last()),
            n => Ok(n as usize),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for HvSocket {
    fn drop(&mut self) {
        // SAFETY: our socket, closed once.
        unsafe { closesocket(self.0) };
    }
}

fn last() -> io::Error {
    // SAFETY: reads the thread's last Winsock error.
    io::Error::from_raw_os_error(unsafe { WSAGetLastError() })
}
