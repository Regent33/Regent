//! Windows: which of Regent's programs run out of a folder. The files of a
//! program that runs can't be replaced. Only what lies in that very folder is
//! ever ended: another program may have the same name, and another Regent may
//! run beside it. So a program is looked at again right before its end.

use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::core::{Owned, HSTRING, PWSTR};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    CreateProcessW, OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    CREATE_NO_WINDOW, PROCESS_ACCESS_RIGHTS, PROCESS_INFORMATION, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, STARTUPINFOW,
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

/// Runs the programs people wait for once, in the background. A virus scanner
/// looks at a program when it first runs: McAfee took 16 seconds for the engine
/// and 27 for the one in the terminal, with a person in front of it.
pub(crate) fn once(dir: &Path) {
    for program in [
        r"bin\regent-deacon.exe",
        r"bin\regent-cli.exe",
        r"app\Regent.exe",
    ] {
        let program = dir.join(program);
        std::thread::spawn(move || say_version(&program));
    }
}

/// Not with `Command`, which starts one program at a time: "Open Regent" would
/// then wait for the scanner as well.
fn say_version(program: &Path) -> windows::core::Result<()> {
    let line = format!("\"{}\" --version\0", program.display());
    let mut line: Vec<u16> = line.encode_utf16().collect();
    let look = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut it = PROCESS_INFORMATION::default();
    // SAFETY: the texts end in a zero and live until the call returns, and both
    // handles are ours to close.
    unsafe {
        CreateProcessW(
            &HSTRING::from(program),
            Some(PWSTR(line.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            None,
            &look,
            &mut it,
        )?;
        drop((Owned::new(it.hProcess), Owned::new(it.hThread)));
    }
    Ok(())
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

#[test]
fn a_program_runs_once_without_holding_anybody_up() {
    let there = crate::launch::windows_program("where.exe");
    assert!(say_version(&there).is_ok());
    assert!(say_version(Path::new(r"C:\no such folder\regent-cli.exe")).is_err());
}
