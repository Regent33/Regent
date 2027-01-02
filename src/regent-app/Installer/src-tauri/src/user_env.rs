//! Windows: the variables that are kept for this person. PATH is changed as it
//! is written, in the same kind of value: the usual calls fill in every
//! `%NAME%` in it for good.

use std::io;
use std::path::Path;
use windows::core::w;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};
use winreg::enums::{RegType, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::{RegKey, RegValue};

/// Whether it wasn't there yet.
pub(crate) fn add_to_path(dir: &Path) -> io::Result<bool> {
    let added = edit_path(&kept()?, |path| with(path, &dir.to_string_lossy()))?;
    announce();
    Ok(added)
}

pub(crate) fn take_from_path(dir: &Path) -> io::Result<()> {
    edit_path(&kept()?, |path| without(path, &dir.to_string_lossy()))?;
    announce();
    Ok(())
}

pub(crate) fn get(name: &str) -> Option<String> {
    kept().ok()?.get_value(name).ok()
}

pub(crate) fn remove(name: &str) {
    let _ = kept().and_then(|all| all.delete_value(name));
    announce();
}

pub(crate) fn set(name: &str, value: &str) -> io::Result<()> {
    kept()?.set_value(name, &value)?;
    announce();
    Ok(())
}

fn kept() -> io::Result<RegKey> {
    RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
}

fn edit_path(key: &RegKey, change: impl FnOnce(&str) -> Option<String>) -> io::Result<bool> {
    let strange = || io::Error::new(io::ErrorKind::InvalidData, "its value is no text");
    let (path, kind) = match key.get_raw_value("Path") {
        Ok(found) if matches!(found.vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) => {
            let (pairs, _) = found.bytes.as_chunks::<2>();
            let wide: Vec<u16> = pairs.iter().map(|two| u16::from_le_bytes(*two)).collect();
            let text = String::from_utf16(&wide).map_err(|_| strange())?;
            (text.trim_end_matches('\0').to_owned(), found.vtype)
        }
        Ok(_) => return Err(strange()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (String::new(), RegType::REG_EXPAND_SZ),
        Err(e) => return Err(e),
    };
    let Some(new) = change(&path) else {
        return Ok(false);
    };
    let bytes: Vec<u8> = (new.encode_utf16().chain([0]))
        .flat_map(u16::to_le_bytes)
        .collect();
    let value = RegValue {
        bytes: bytes.into(),
        vtype: kind,
    };
    key.set_raw_value("Path", &value).map(|()| true)
}

/// `C:\X\bin` and `c:/x/bin/` are one folder.
fn plain(entry: &str) -> String {
    let entry = entry.trim_matches('"').replace('/', "\\").to_lowercase();
    entry.trim_end_matches('\\').to_owned()
}

/// `None` when nothing is to change.
fn with(path: &str, dir: &str) -> Option<String> {
    let there = path.split(';').any(|entry| plain(entry) == plain(dir));
    let rest = if path.is_empty() { "" } else { ";" };
    (!there).then(|| format!("{dir}{rest}{path}"))
}

fn without(path: &str, dir: &str) -> Option<String> {
    let all: Vec<&str> = path.split(';').collect();
    let keep = all.iter().filter(|entry| plain(entry) != plain(dir));
    let keep: Vec<&str> = keep.copied().collect();
    (keep.len() != all.len()).then(|| keep.join(";"))
}

/// Explorer otherwise hands out its old copy until the next sign-in.
fn announce() {
    let (all, nothing, what) = (HWND_BROADCAST, WPARAM(0), w!("Environment"));
    let what = LPARAM(what.as_ptr() as isize);
    // SAFETY: the text lives for ever, and a window that hangs doesn't hold this up.
    unsafe {
        SendMessageTimeoutW(
            all,
            WM_SETTINGCHANGE,
            nothing,
            what,
            SMTO_ABORTIFHUNG,
            5000,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a key of the test's own: nobody's PATH is touched.
    #[test]
    fn path_keeps_its_words_and_its_kind() {
        let own = format!(r"Software\RegentSetupTest-{}", std::process::id());
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = user.create_subkey(&own).unwrap();
        let now = || {
            let value = key.get_raw_value("Path").unwrap();
            (key.get_value::<String, _>("Path").unwrap(), value.vtype)
        };
        let bin = r"D:\Zoë's ✓\bin";
        // No PATH of their own yet.
        assert!(edit_path(&key, |p| with(p, bin)).unwrap());
        assert_eq!(now(), (bin.to_owned(), RegType::REG_EXPAND_SZ));

        for kind in [RegType::REG_SZ, RegType::REG_EXPAND_SZ] {
            let theirs = r"%USERPROFILE%\bin;C:\Jürgen\x;";
            let bytes = (theirs.encode_utf16().chain([0])).flat_map(u16::to_le_bytes);
            let value = RegValue {
                bytes: bytes.collect::<Vec<u8>>().into(),
                vtype: kind.clone(),
            };
            key.set_raw_value("Path", &value).unwrap();
            assert!(edit_path(&key, |p| with(p, bin)).unwrap());
            assert_eq!(now(), (format!("{bin};{theirs}"), kind.clone()));
            let again = r"d:/zoë's ✓/BIN/";
            assert!(!edit_path(&key, |p| with(p, again)).unwrap(), "twice");
            assert!(edit_path(&key, |p| without(p, again)).unwrap());
            assert_eq!(now(), (theirs.to_owned(), kind));
            assert!(!edit_path(&key, |p| without(p, bin)).unwrap());
        }
        user.delete_subkey_all(&own).unwrap();
    }
}
