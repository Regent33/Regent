//! The one way Regent starts a helper program: git, ffmpeg, PowerShell, the
//! document renderer.
//!
//! They run with the owner's full rights, outside the sandbox, while Regent
//! itself stands in the folder the agent works in. Nothing lying there may
//! decide what runs: a `git.cmd`, a `yt_dlp.py`, a `bunfig.toml` that the
//! agent wrote or a downloaded project brought along did (blind review,
//! 2026-12-28). `scripts/tests/test_helpers.py` finds a start that goes
//! around this.

use crate::child_env::without_keys;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where helpers run: a folder only an administrator can write to, so give
/// them full paths.
#[must_use]
pub fn folder() -> PathBuf {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
        }
        let mut buffer = [0u16; 260];
        // Asked of Windows, not read from a variable any program can change.
        // SAFETY: the buffer and its length match.
        let n = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), 260) } as usize;
        PathBuf::from(String::from_utf16_lossy(&buffer[..n.min(260)]))
    }
    #[cfg(not(windows))]
    PathBuf::from("/")
}

/// `program` by its full path, in [`folder`], without Regent's keys and
/// without a console window. One that isn't here fails to start as always
/// (`NotFound`). For tokio: `Command::from(helper(..))`.
#[must_use]
pub fn helper(program: impl AsRef<Path>) -> Command {
    let mut cmd = Command::new(full(program));
    cmd.current_dir(folder());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
    without_keys(&mut cmd);
    cmd
}

/// What Regent's own programs do before anything else.
pub fn first_thing() {
    no_libraries_from_here();
    #[cfg(unix)]
    crate::start_env::out_of_sight();
}

/// From then on Windows looks for no library in the folder they stand in. The
/// terminal panel asks for a `conpty.dll` by its bare name, and one that a command
/// had left there was loaded into the engine (2026-12-29). Programs it starts look
/// as always.
///
/// ponytail: someone who has `.` on PATH still means that folder.
pub fn no_libraries_from_here() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn SetDllDirectoryW(path: *const u16) -> i32;
        }
        // SAFETY: an empty string, ended by its NUL.
        unsafe { SetDllDirectoryW([0u16].as_ptr()) };
    }
}

/// Always a full path: what [`find`] says, else one where nothing is.
#[must_use]
pub fn full(program: impl AsRef<Path>) -> PathBuf {
    let program = program.as_ref();
    find(program).unwrap_or_else(|| folder().join(program))
}

/// The full path of `program`, if it is here: a full path as it is, a name from
/// Windows' own folders and then from PATH. Never the current folder, which a relative
/// PATH entry (`.`, or an empty one) also means, nor a folder in it that is
/// on PATH, such as a project's `.venv` or `node_modules/.bin`.
#[must_use]
pub fn find(program: impl AsRef<Path>) -> Option<PathBuf> {
    let program = program.as_ref();
    if program.components().count() != 1 {
        let there = program.is_absolute() && is_file(program);
        return there.then(|| program.to_path_buf());
    }
    // With no ending, what Windows would start under that name.
    let names = match cfg!(windows) && program.extension().is_none() {
        true => ["exe", "cmd", "bat"]
            .map(|e| program.with_extension(e))
            .to_vec(),
        false => vec![program.to_path_buf()],
    };
    let work = work_folder();
    // Without a PATH, where macOS and Linux look by themselves.
    let path = std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into());
    let on_path = std::env::split_paths(&path).filter(|dir| dir.is_absolute());
    let mut files = (system().into_iter().chain(on_path))
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)));
    files.find(|file| is_file(file) && !work.as_deref().is_some_and(|w| lies_in(file, w)))
}

/// Windows' own folders, before PATH as Windows has them: Git and others bring
/// a `whoami` of their own that answers differently.
fn system() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let system = folder();
    let shell = system.join("WindowsPowerShell").join("v1.0");
    let windows = system.parent().map(Path::to_path_buf);
    [Some(system), Some(shell), windows]
        .into_iter()
        .flatten()
        .collect()
}

/// A file, or one of the Microsoft Store's stand-ins for a program (`pwsh`,
/// `python`), which can be started but not looked into.
fn is_file(path: &Path) -> bool {
    path.is_file() || path.symlink_metadata().is_ok_and(|m| m.is_file())
}

/// The folder Regent stands in, unless the home folder lies in it: no sandbox
/// writes there, and most of the owner's own programs do.
///
/// ponytail: the current folder only. A chat in another folder of the App can
/// still have that folder's own programs, if the owner put them on PATH.
fn work_folder() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?.canonicalize().ok()?;
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    (!home.is_some_and(|home| home.starts_with(&here))).then_some(here)
}

/// Whether `file`, or what it links to, lies in `folder`.
fn lies_in(file: &Path, folder: &Path) -> bool {
    [file.parent(), Some(file)]
        .into_iter()
        .flatten()
        .any(|p| p.canonicalize().is_ok_and(|p| p.starts_with(folder)))
}
