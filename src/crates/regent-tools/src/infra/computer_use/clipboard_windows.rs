//! The clipboard, lent for one paste and given back as it was.

use std::ffi::c_void;
use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::System::DataExchange as cb;
use windows_sys::Win32::System::Memory as mem;

const UNICODE_TEXT: u32 = 13;
/// Windows makes these itself from the ones kept.
const MADE: &[u32] = &[1, 2, 7, 16, 17];
/// Text, a list of files, a picture, sound.
const PLAIN: &[u32] = &[UNICODE_TEXT, 8, 12, 15];
/// Other kinds that are nothing but bytes. A program that keeps something of
/// its own here (Word, Excel, Explorer) is not on the list: a copy of it isn't
/// the same.
const NAMED: &[&str] = &[
    "HTML Format",
    "Rich Text Format",
    "PNG",
    "text/html",
    "Chromium ",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
    "ExcludeClipboardContentFromMonitorProcessing",
    "Clipboard Viewer Ignore",
    "vscode-editor-data",
];
/// The notes Windows' OLE keeps beside what a program put there. They hold none
/// of it, and are made anew from the rest; a kind that only OLE can give (a
/// sheet, a document) stands there under its own name, and ends it.
const NOTES: &[&str] = &["DataObject", "Ole Private Data"];
/// A clipboard history and other programs that watch leave these alone.
const UNSEEN: &[&str] = &[
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];
const MOST: usize = 32 << 20;

/// What was on the clipboard. Dropped, it is there again, unless somebody
/// copied something in the meantime.
pub struct Lent {
    was: Vec<(u32, Vec<u8>)>,
    after: u32,
}

/// The clipboard, open; closed on the way out.
struct Open;

impl Open {
    fn new() -> Option<Self> {
        // Another program may have it open for a moment.
        for _ in 0..5 {
            // SAFETY: no window: the current task opens it.
            if unsafe { cb::OpenClipboard(std::ptr::null_mut()) } != 0 {
                return Some(Self);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        None
    }

    /// Everything on it, or `None` when some of it couldn't be put back.
    fn all(&self) -> Option<Vec<(u32, Vec<u8>)>> {
        let (mut kept, mut size, mut format) = (Vec::new(), 0, 0);
        loop {
            // SAFETY: walks the formats of the open clipboard, 0 at the end.
            format = unsafe { cb::EnumClipboardFormats(format) };
            if format == 0 {
                return Some(kept);
            }
            if MADE.contains(&format) {
                continue;
            }
            if !PLAIN.contains(&format) {
                let name = name(format);
                if NOTES.contains(&name.as_str()) {
                    continue;
                }
                NAMED.iter().find(|known| name.starts_with(**known))?;
            }
            let bytes = read(format)?;
            size += bytes.len();
            if size > MOST {
                return None;
            }
            kept.push((format, bytes));
        }
    }

    fn fill(&self, all: &[(u32, Vec<u8>)]) -> bool {
        // SAFETY: the clipboard is open.
        let emptied = unsafe { cb::EmptyClipboard() } != 0;
        emptied && all.iter().all(|(format, bytes)| write(*format, bytes))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: opened by `new`.
        unsafe { cb::CloseClipboard() };
    }
}

fn called(name: &str) -> u32 {
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a live, terminated name.
    unsafe { cb::RegisterClipboardFormatW(wide.as_ptr()) }
}

fn name(format: u32) -> String {
    let mut buf = [0u16; 128];
    // SAFETY: an owned buffer of the stated size.
    let len = unsafe { cb::GetClipboardFormatNameW(format, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

fn read(format: u32) -> Option<Vec<u8>> {
    // SAFETY: the clipboard is open, so its memory stays; it is locked while
    // it is copied, for exactly its size.
    unsafe {
        let handle: *mut c_void = cb::GetClipboardData(format);
        if handle.is_null() {
            return None;
        }
        let size = mem::GlobalSize(handle);
        let from = mem::GlobalLock(handle).cast::<u8>();
        if from.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(from, size).to_vec();
        mem::GlobalUnlock(handle);
        Some(bytes)
    }
}

fn write(format: u32, bytes: &[u8]) -> bool {
    // SAFETY: new memory of the stated size, filled while locked. Windows owns
    // it once `SetClipboardData` took it; otherwise it is freed here.
    unsafe {
        let handle = mem::GlobalAlloc(mem::GMEM_MOVEABLE, bytes.len().max(1));
        if handle.is_null() {
            return false;
        }
        let to = mem::GlobalLock(handle).cast::<u8>();
        if to.is_null() {
            GlobalFree(handle);
            return false;
        }
        to.write(0);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
        mem::GlobalUnlock(handle);
        if cb::SetClipboardData(format, handle).is_null() {
            GlobalFree(handle);
            return false;
        }
        true
    }
}

/// `html` as "HTML Format" wants it: with where each part of it begins, in bytes.
fn page(html: &str) -> Vec<u8> {
    const OPEN: &str = "<html><body><!--StartFragment-->";
    const CLOSE: &str = "<!--EndFragment--></body></html>";
    let head = |at: [usize; 4]| {
        let [page, end, from, to] = at;
        format!(
            "Version:0.9\r\nStartHTML:{page:010}\r\nEndHTML:{end:010}\r\n\
             StartFragment:{from:010}\r\nEndFragment:{to:010}\r\n"
        )
    };
    let begins = head([0; 4]).len();
    let (from, to) = (begins + OPEN.len(), begins + OPEN.len() + html.len());
    let head = head([begins, to + CLOSE.len(), from, to]);
    format!("{head}{OPEN}{html}{CLOSE}\0").into_bytes()
}

/// Puts `text` there, and `html` beside it for who takes that, until the answer
/// is dropped. `None`: nothing was touched.
#[must_use]
pub fn lend(text: &str, html: Option<&str>) -> Option<Lent> {
    let open = Open::new()?;
    let was = open.all()?;
    let mut lines = text.replace("\r\n", "\n").replace('\n', "\r\n");
    lines.push('\0');
    let units = lines.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut all = vec![(UNICODE_TEXT, units)];
    all.extend(html.map(|html| (called("HTML Format"), page(html))));
    all.extend(UNSEEN.iter().map(|name| (called(name), vec![0; 4])));
    if !open.fill(&all) {
        open.fill(&was);
        return None;
    }
    drop(open);
    // SAFETY: a plain lookup.
    let after = unsafe { cb::GetClipboardSequenceNumber() };
    Some(Lent { was, after })
}

impl Drop for Lent {
    fn drop(&mut self) {
        // SAFETY: a plain lookup.
        if unsafe { cb::GetClipboardSequenceNumber() } == self.after
            && let Some(open) = Open::new()
        {
            open.fill(&self.was);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::page;

    #[test]
    fn a_page_says_where_its_own_part_begins_and_ends() {
        let page = String::from_utf8(page("<b>Café</b>")).unwrap();
        let at = |name: &str| -> usize {
            let after = page.split_once(name).unwrap().1;
            after[1..11].parse().unwrap()
        };
        assert_eq!(&page[at("StartFragment")..at("EndFragment")], "<b>Café</b>");
        assert!(page[at("StartHTML")..].starts_with("<html>"));
        assert!(page[..at("EndHTML")].ends_with("</html>"));
    }
}
