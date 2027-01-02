//! Windows: which of Regent's programs run out of a folder. The files of a
//! program that runs can't be replaced. Only what lies in that very folder is
//! ever ended: another program may have the same name, and another Regent may
//! run beside it. So a program is looked at again right before its end.

use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::core::{Owned, PWSTR};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

/// What a person has open.
const OPEN: [&str; 3] = ["regent.exe", "regent-desktop.exe", "regent-cli.exe"];
const ENGINE: &str = "regent-deacon.exe";
const HELPERS: [&str; 2] = ["regent-gateway.exe", "regent-voice-server.exe"];

struct Program {
    pid: u32,
    parent: u32,
    name: String,
}

/// Says what to do when a person has the Regent in `dir` open. What has a
/// window is theirs to close.
pub(crate) fn none_open(dir: &Path) -> Result<(), String> {
    let all = all();
    let open = |name: &str| OPEN.contains(&name);
    let by_one = |p: &Program| all.iter().any(|by| by.pid == p.parent && open(&by.name));
    let mut his = all.iter().filter(|p| is_his(p, dir));
    match his.any(|p| open(&p.name) || by_one(p)) {
        true => Err(
            "Regent is open. Close the App and his terminal windows, then try again. \
                     Nothing was changed."
                .into(),
        ),
        false => Ok(()),
    }
}

/// Ends what runs out of `dir`: the voice and messaging, which have no window,
/// and the App too once Regent is to go (`all_of_it`). The engine first writes
/// down what it learned, and then ends by itself.
pub(crate) fn end(dir: &Path, all_of_it: bool) {
    let goes = |p: &Program| (all_of_it || !OPEN.contains(&p.name.as_str())) && is_his(p, dir);
    let his = || all().into_iter().filter(goes);
    his()
        .filter(|p| p.name != ENGINE)
        .for_each(|p| stop(&p, dir));
    let until = Instant::now() + Duration::from_secs(25);
    while his().next().is_some() && Instant::now() < until {
        sleep(Duration::from_millis(500));
    }
    his().for_each(|p| stop(&p, dir));
}

fn all() -> Vec<Program> {
    let mut found = Vec::new();
    // SAFETY: a snapshot of our own, and an entry that says how big it is.
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return found;
        };
        let list = Owned::new(list);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(*list, &mut entry);
        while more.is_ok() {
            let name = entry.szExeFile.split(|c| *c == 0).next().unwrap_or(&[]);
            found.push(Program {
                pid: entry.th32ProcessID,
                parent: entry.th32ParentProcessID,
                name: String::from_utf16_lossy(name).to_lowercase(),
            });
            more = Process32NextW(*list, &mut entry);
        }
    }
    found
}

fn is_his(program: &Program, dir: &Path) -> bool {
    let name = program.name.as_str();
    let known = OPEN.contains(&name) || HELPERS.contains(&name) || name == ENGINE;
    known && open(program.pid, PROCESS_ACCESS_RIGHTS(0)).is_some_and(|it| lies_in(*it, dir))
}

fn open(pid: u32, also: PROCESS_ACCESS_RIGHTS) -> Option<Owned<HANDLE>> {
    // SAFETY: a plain call; the handle is ours to close.
    unsafe {
        let it = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | also, false, pid);
        it.ok().map(|it| Owned::new(it))
    }
}

fn lies_in(program: HANDLE, dir: &Path) -> bool {
    let mut path = [0u16; 2048];
    let (at, mut len) = (PWSTR(path.as_mut_ptr()), path.len() as u32);
    // SAFETY: the buffer and its length match, and the handle is open.
    let told = unsafe { QueryFullProcessImageNameW(program, PROCESS_NAME_WIN32, at, &mut len) };
    let path = String::from_utf16_lossy(&path[..len as usize]).to_lowercase();
    told.is_ok() && PathBuf::from(path).starts_with(dir.to_string_lossy().to_lowercase())
}

fn stop(program: &Program, dir: &Path) {
    // The number could be another program's by now: asked of what is held open.
    let it = open(program.pid, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE);
    if let Some(it) = it.filter(|it| lies_in(**it, dir)) {
        // SAFETY: a handle with the rights these two need.
        unsafe {
            let _ = TerminateProcess(*it, 1);
            WaitForSingleObject(*it, 5000);
        }
    }
}
