//! The programs in a folder, and the mark each of them wears (`programs.rs`).

use super::security::sd_from_sddl;
use super::sys::{Handle, wide};
use super::walk::verbatim;
use std::io;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Security::{LABEL_SECURITY_INFORMATION, SetKernelObjectSecurity};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateFileW, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, GetFileInformationByHandle, GetFinalPathNameByHandleW, OPEN_EXISTING,
    READ_CONTROL, WRITE_OWNER,
};

/// Gives each of them this mark, some at a time. Returns those that are gone.
pub(super) fn wear_all(root: &Path, programs: &[PathBuf], label: &str) -> Vec<PathBuf> {
    let some = |some: &[PathBuf]| -> Vec<PathBuf> {
        let failed = some
            .iter()
            .filter_map(|one| Some((one, wear(root, one, label).err()?)));
        let gone = failed.filter(|(one, error)| {
            tracing::debug!(%error, program = %one.display(), "sandbox: a program's mark stays");
            error.kind() == io::ErrorKind::NotFound
        });
        gone.map(|(one, _)| one.clone()).collect()
    };
    if programs.len() < 16 {
        return some(programs);
    }
    std::thread::scope(|at_once| {
        let parts = programs.chunks(programs.len().div_ceil(8));
        let parts: Vec<_> = parts.map(|part| at_once.spawn(|| some(part))).collect();
        parts
            .into_iter()
            .flat_map(|part| part.join().unwrap_or_default())
            .collect()
    })
}

pub(super) fn is_program(path: &Path) -> bool {
    let end = path.extension().unwrap_or_default();
    end.eq_ignore_ascii_case("exe") || end.eq_ignore_ascii_case("com")
}

/// The programs at and below `top`. What a link leads to lies elsewhere.
pub(super) fn below(top: &Path) -> Vec<PathBuf> {
    let (mut found, mut todo) = (Vec::new(), vec![top.to_path_buf()]);
    if is_program(top) && top.is_file() {
        return todo;
    }
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => todo.push(entry.path()),
                Ok(kind) if kind.is_file() && is_program(&entry.path()) => found.push(entry.path()),
                _ => {}
            }
        }
    }
    found
}

/// Gives one file this mark and no other. A command shaped this tree: a link
/// called like a program, or a folder that leads out of the project, is left.
fn wear(root: &Path, program: &Path, label: &str) -> io::Result<()> {
    let descriptor = sd_from_sddl(label)?;
    let name = wide(verbatim(program));
    // SAFETY: a NUL-terminated name; `Handle` closes what was opened.
    let file = Handle(unsafe {
        CreateFileW(
            name.as_ptr(),
            READ_CONTROL | WRITE_OWNER,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        )
    });
    if file.0 == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    if !lies_in(root, &file)? {
        return Err(io::Error::other("it leads out of the project"));
    }
    // Not the call that also works out what is inherited: that would put the
    // folder's mark back at once.
    // SAFETY: an open file and a valid descriptor.
    match unsafe { SetKernelObjectSecurity(file.0, LABEL_SECURITY_INFORMATION, descriptor.0) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn lies_in(root: &Path, file: &Handle) -> io::Result<bool> {
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    let mut path = [0u16; 32_768];
    // SAFETY: an open file, and buffers as long as they say.
    let len = unsafe {
        if GetFileInformationByHandle(file.0, &mut about) == 0 {
            return Err(io::Error::last_os_error());
        }
        GetFinalPathNameByHandleW(file.0, path.as_mut_ptr(), path.len() as u32, 0) as usize
    };
    if len == 0 || len >= path.len() {
        return Err(io::Error::last_os_error());
    }
    let plain =
        about.dwFileAttributes & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY) == 0;
    Ok(plain && Path::new(&String::from_utf16_lossy(&path[..len])).starts_with(root))
}
