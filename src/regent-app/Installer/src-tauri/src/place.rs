//! Windows: puts the engine and the terminal program in place.
//!
//! Setup does this itself. Until 2027-01-02 a script did it, started from the
//! temp folder. One that ends programs and replaces files from there is what
//! McAfee took for an attack: it removed the script, and nobody with McAfee
//! could install Regent.

use crate::uninstall::{self, patiently, remove_tree, AFTER, BEFORE};
use crate::{log, running, tidily, user_env, wire, InstallOptions};
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use tauri::AppHandle;
use windows::core::HSTRING;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

/// `old`: the other folder that Regent is in so far.
pub async fn core(
    app: &AppHandle,
    options: &InstallOptions,
    archive: PathBuf,
    old: Option<PathBuf>,
) -> Result<(), String> {
    let dir = std::path::absolute(&options.install_dir)
        .map_err(|e| format!("{}: {e}", options.install_dir))?;
    let bin = dir.join("bin");
    log(app, "  unpacking".into());
    let note = tokio::task::spawn_blocking(move || {
        for dir in old.iter().chain([&dir]) {
            running::none_open(dir)?;
        }
        tidily(&dir, || put(&archive, &dir))
    })
    .await
    .map_err(|e| format!("unpacking: {e}"))??;
    note.into_iter().for_each(|note| log(app, note));
    log(app, format!("  installed to {}", bin.display()));
    if options.add_to_path && user_env::add_to_path(&bin).map_err(|e| format!("PATH: {e}"))? {
        log(app, "  on your PATH: a new terminal knows `regent`".into());
    }
    Ok(())
}

/// Puts what `archive` holds into `dir\bin`: all of it, or nothing. Returns what
/// else there is to say.
fn put(archive: &Path, dir: &Path) -> Result<Option<String>, String> {
    running::none_open(dir)?;
    let bin = dir.join("bin");
    broken_off(dir, &bin);
    let fresh = dir.join(format!("{AFTER}{}", std::process::id()));
    let done = unpack(archive, &fresh).and_then(|()| {
        // Unpacking takes a moment, and the App may have been opened meanwhile.
        running::none_open(dir)?;
        running::end(dir, false);
        switch(&fresh, &bin)
    });
    let _ = fs::remove_dir_all(&fresh);
    done
}

/// Puts right what a Setup left that was closed, or switched off, half way.
fn broken_off(dir: &Path, bin: &Path) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let (at, name) = (
            entry.path(),
            entry.file_name().to_string_lossy().into_owned(),
        );
        let _ = match () {
            () if name.starts_with(AFTER) => fs::remove_dir_all(at),
            () if name.starts_with(BEFORE) && !bin.exists() => fs::rename(at, bin),
            () if name.starts_with(BEFORE) => tidy(&at, bin),
            () => Ok(()),
        };
    }
}

fn unpack(archive: &Path, to: &Path) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("unpacking {}: {e}", archive.display());
    let file = File::open(archive).map_err(|e| failed(&e))?;
    let mut zip = zip::ZipArchive::new(BufReader::new(file)).map_err(|e| failed(&e))?;
    fs::create_dir_all(to).map_err(|e| failed(&e))?;
    // The App comes after this, and a full disk makes trouble everywhere.
    let needs = zip.decompressed_size().unwrap_or(0) as u64 + (100 << 20);
    if let Some(free) = free(to).filter(|free| *free < needs) {
        return Err(format!(
            "Regent needs {} MB on that disk, and {} MB are free. Nothing was changed.",
            needs >> 20,
            free >> 20
        ));
    }
    zip.extract(to).map_err(|e| failed(&e))?;
    if !to.join("regent-cli.exe").is_file() {
        return Err("that archive holds no Regent. Nothing was changed.".into());
    }
    // `%~dp0` is the folder this file is in: a written-out path breaks for a
    // user name with letters outside ASCII.
    let command = "@echo off\r\n\"%~dp0regent-cli.exe\" %*\r\n";
    fs::write(to.join("regent.cmd"), command).map_err(|e| failed(&e))
}

fn free(at: &Path) -> Option<u64> {
    let mut free = 0;
    // SAFETY: the text and the number live until the call returns.
    let told = unsafe { GetDiskFreeSpaceExW(&HSTRING::from(at), Some(&mut free), None, None) };
    told.is_ok().then_some(free)
}

/// Puts the new folder in place of the old one. A virus scanner looks at the
/// new files first and holds them for a moment.
fn switch(fresh: &Path, bin: &Path) -> Result<Option<String>, String> {
    let old = bin.with_file_name(format!("{BEFORE}{}", std::process::id()));
    let had = bin.exists();
    if had {
        patiently(|| fs::rename(bin, &old)).map_err(|_| {
            let bin = bin.display();
            format!(
                "{bin} is in use. Close the programs and terminals that use it, then try again. \
                 Nothing was changed."
            )
        })?;
    }
    if let Err(e) = patiently(|| fs::rename(fresh, bin)) {
        if had {
            let _ = patiently(|| fs::rename(&old, bin));
        }
        return Err(format!("{}: {e}", bin.display()));
    }
    let old = old.as_path();
    let left = |_| {
        format!(
            "  note: a part of the version before is still in {}",
            old.display()
        )
    };
    Ok((had.then(|| tidy(old, bin)).and_then(Result::err)).map(left))
}

/// What isn't part of a release stays: ffmpeg, and anything of yours.
fn tidy(old: &Path, bin: &Path) -> io::Result<()> {
    for entry in fs::read_dir(old)? {
        let entry = entry?;
        let to = bin.join(entry.file_name());
        if !to.exists() {
            fs::rename(entry.path(), to)?;
        }
    }
    remove_tree(old)
}

/// Regent has moved from `old` to `new`, so what is left there goes. What can't
/// is said: the new one works already.
pub fn moved(app: &AppHandle, old: &Path, new: &Path) {
    let (was, is) = (old.join("bin"), new.join("bin"));
    running::end(old, false);
    for file in fs::read_dir(&was).into_iter().flatten().flatten() {
        let to = is.join(file.file_name());
        if file.path().is_file() && !to.exists() {
            let _ = fs::copy(file.path(), to);
        }
    }
    wire::follow(app, old, new);
    let _ = user_env::take_from_path(&was);
    for name in ["app", "bin"] {
        if let Err(e) = uninstall::remove_dir(app, old, name) {
            log(app, format!("  note: {e}"));
        }
    }
    let _ = fs::remove_file(old.join(wire::UNINSTALLER_NAME));
    // Only when nothing else is in it.
    let _ = fs::remove_dir(old);
    log(app, format!("  moved from {}", old.display()));
}

#[cfg(test)]
mod tests;
