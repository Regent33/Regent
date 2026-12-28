//! A PDF's text, read by a program of its own. A 622-byte PDF whose form draws
//! itself ran the reader out of stack, and that ends a program, with every
//! chat and job in it (blind audit 2026-12-28). Now it ends only the reader.

use super::extractors::MAX_TEXT;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const FLAG: &str = "--read-pdf";
const LIMIT: Duration = Duration::from_secs(120);

/// The program that reads PDFs when started with [`FLAG`].
static READER: OnceLock<PathBuf> = OnceLock::new();

/// The first thing in the `main` of a program that has the tools. `true`: it
/// was started to read one PDF, has done so, and must end.
#[must_use]
pub fn was_to_read_a_pdf() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|first| first != FLAG) {
        if let Ok(me) = std::env::current_exe() {
            read_pdfs_with(me);
        }
        return false;
    }
    let path = PathBuf::from(args.next().unwrap_or_default());
    match pdf_extract::extract_text(path) {
        // After a NUL: the reader's library prints things of its own.
        Ok(text) => drop(std::io::stdout().write_all(format!("\0{text}").as_bytes())),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1)
        }
    }
    true
}

pub fn read_pdfs_with(program: PathBuf) {
    let _ = READER.set(program);
}

pub(super) fn text(path: &Path) -> Result<String, String> {
    let failed = |why: &str| format!("PDF extraction failed for {}: {why}", path.display());
    let Some(reader) = READER.get() else {
        return pdf_extract::extract_text(path).map_err(|e| failed(&e.to_string()));
    };
    let mut command = Command::new(reader);
    command.arg(FLAG).arg(path).stdin(Stdio::null());
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = (crate::infra::child::prep_std(&mut command).spawn())
        .map_err(|e| failed(&e.to_string()))?;
    let (out, err) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let began = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if began.elapsed() < LIMIT => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("it takes too long to read"));
            }
        }
    };
    let (out, err) = (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
    );
    if out.len() as u64 > MAX_TEXT {
        return Err(failed("it holds more text than any book"));
    }
    let start = out.iter().position(|byte| *byte == 0).map(|at| at + 1);
    match (ended, start) {
        (true, Some(start)) => Ok(String::from_utf8_lossy(&out[start..]).into_owned()),
        _ => {
            let why = String::from_utf8_lossy(&err);
            let why = why.lines().next().filter(|_| err.len() < 2000);
            Err(failed(why.unwrap_or("the file may be damaged")))
        }
    }
}

fn drain(from: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut all = Vec::new();
        if let Some(from) = from {
            let _ = from.take(MAX_TEXT + 1).read_to_end(&mut all);
        }
        all
    })
}
