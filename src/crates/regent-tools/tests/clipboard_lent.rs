//! The clipboard is lent for one paste and is the same afterwards. In a window
//! station of its own, which has a clipboard of its own: the one of whoever is
//! at the computer isn't touched.
#![cfg(windows)]

#[path = "../src/infra/computer_use/clipboard_windows.rs"]
mod clipboard;

use clipboard::lend;
use std::ptr::null;
use windows_sys::Win32::System::DataExchange as cb;
use windows_sys::Win32::System::StationsAndDesktops as ws;

const TEXT: u32 = 13;
const PICTURE: u32 = 8;

/// Puts these there, as another program would.
fn copied(all: &[(u32, &[u8])]) {
    use windows_sys::Win32::System::Memory as mem;
    // SAFETY: new memory of the stated sizes, handed over to Windows.
    unsafe {
        assert_ne!(cb::OpenClipboard(std::ptr::null_mut()), 0);
        cb::EmptyClipboard();
        for (format, bytes) in all {
            let handle = mem::GlobalAlloc(mem::GMEM_MOVEABLE, bytes.len());
            let to = mem::GlobalLock(handle).cast::<u8>();
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
            mem::GlobalUnlock(handle);
            assert!(!cb::SetClipboardData(*format, handle).is_null());
        }
        cb::CloseClipboard();
    }
}

fn there(format: u32) -> Option<Vec<u8>> {
    use windows_sys::Win32::System::Memory as mem;
    // SAFETY: read while the clipboard is open and the memory locked.
    unsafe {
        assert_ne!(cb::OpenClipboard(std::ptr::null_mut()), 0);
        let handle = cb::GetClipboardData(format);
        let bytes = (!handle.is_null()).then(|| {
            let from = mem::GlobalLock(handle).cast::<u8>();
            let bytes = std::slice::from_raw_parts(from, mem::GlobalSize(handle)).to_vec();
            mem::GlobalUnlock(handle);
            bytes
        });
        cb::CloseClipboard();
        bytes
    }
}

fn text() -> Option<String> {
    let bytes = there(TEXT)?;
    let units: Vec<u16> = bytes
        .as_chunks()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    let all = String::from_utf16_lossy(&units);
    Some(all.split('\0').next().unwrap_or_default().to_owned())
}

fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[test]
fn it_is_given_back_as_it_was() {
    // SAFETY: a new, nameless station for this process alone.
    unsafe {
        let own = ws::CreateWindowStationW(null(), 0, 0x37F, null());
        assert!(!own.is_null() && ws::SetProcessWindowStation(own) != 0);
    }
    // Text and a picture.
    let picture: Vec<u8> = [40u32, 1, 1, 1 | 32 << 16, 0, 4, 0, 0, 0, 0, 7]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    copied(&[(TEXT, &wide("mine")), (PICTURE, &picture)]);
    let lent = lend("one\ntwo", None).expect("lent");
    assert_eq!(text().as_deref(), Some("one\r\ntwo"));
    assert_eq!(there(PICTURE), None);
    drop(lent);
    assert_eq!(text().as_deref(), Some("mine"));
    assert_eq!(there(PICTURE).unwrap()[..picture.len()], picture[..]);

    // Copied in the meantime: that stays.
    let lent = lend("three", None).expect("lent");
    copied(&[(TEXT, &wide("newer"))]);
    drop(lent);
    assert_eq!(text().as_deref(), Some("newer"));

    // A program's own kind can't be given back, so nothing is touched.
    let name: Vec<u16> = "Embed Source\0".encode_utf16().collect();
    // SAFETY: a live, terminated name.
    let own = unsafe { cb::RegisterClipboardFormatW(name.as_ptr()) };
    copied(&[(TEXT, &wide("cells")), (own, &[1, 2, 3])]);
    assert!(lend("four", None).is_none());
    assert_eq!(text().as_deref(), Some("cells"));

    // OLE's notes beside a picture are none of its own.
    let notes: Vec<u16> = "Ole Private Data\0".encode_utf16().collect();
    // SAFETY: a live, terminated name.
    let notes = unsafe { cb::RegisterClipboardFormatW(notes.as_ptr()) };
    copied(&[(PICTURE, &picture), (notes, &[1, 2, 3])]);
    drop(lend("four", Some("<b>four</b>")).expect("lent"));
    assert_eq!(there(PICTURE).unwrap()[..picture.len()], picture[..]);

    // Nothing there, and nothing there again.
    copied(&[]);
    drop(lend("five", None).expect("lent"));
    assert_eq!(text(), None);
}
