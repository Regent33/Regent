//! One HTTPS download through the curl that comes with the computer (part of
//! Windows since 2018). The App has no HTTP or TLS code of its own, and one
//! file now and then is not worth adding some. Redirects are followed here,
//! not by curl, so each new address is checked before it is asked.

use super::{release, Problem};
use std::future::Future;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tauri::Url;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStdout, Command};

const MAX_HOPS: usize = 5;
const MAX_HEAD: u64 = 64 * 1024;

/// Gives `take` each piece of the file at `first`, with the whole size when the
/// server says it. Stops past `limit` bytes, or after `silence` without a byte.
/// Dropping the future ends curl.
pub(super) async fn get(
    first: &Url,
    limit: u64,
    silence: Duration,
    mut take: impl FnMut(&[u8], Option<u64>) -> Result<(), Problem>,
) -> Result<(), Problem> {
    let mut address = first.clone();
    for _ in 0..=MAX_HOPS {
        let (mut curl, mut out) = start(&address)?;
        let head = in_time(silence, read_head(&mut out)).await?;
        match head.status {
            200 => {}
            301 | 302 | 303 | 307 | 308 => {
                let next = head.location.and_then(|to| address.join(&to).ok());
                address = next.ok_or(Problem::Network)?;
                if !release::allowed(first, &address) {
                    return Err(Problem::Redirect);
                }
                continue;
            }
            404 => return Err(Problem::NoSetup),
            _ => return Err(Problem::Network),
        }
        if head.length.is_some_and(|whole| whole > limit) {
            return Err(Problem::Mismatch);
        }
        let mut got = 0;
        let mut piece = vec![0; 64 * 1024];
        loop {
            let n = in_time(silence, out.read(&mut piece)).await?;
            if n == 0 {
                break;
            }
            got += n as u64;
            if got > limit {
                return Err(Problem::Mismatch);
            }
            take(&piece[..n], head.length)?;
        }
        // curl fails when fewer bytes came than the server promised.
        let ended = in_time(silence, curl.wait()).await?;
        return ended.success().then_some(()).ok_or(Problem::Network);
    }
    Err(Problem::Network)
}

async fn in_time<T>(
    silence: Duration,
    work: impl Future<Output = std::io::Result<T>>,
) -> Result<T, Problem> {
    match tokio::time::timeout(silence, work).await {
        Ok(Ok(done)) => Ok(done),
        _ => Err(Problem::Network),
    }
}

fn start(address: &Url) -> Result<(Child, BufReader<ChildStdout>), Problem> {
    let mut curl = Command::new(program());
    // `--disable` comes first: a .curlrc could switch the certificate check off.
    // `--globoff`: brackets in an address are plain text, not a pattern.
    curl.args(["--disable", "--silent", "--include", "--no-buffer"])
        .args(["--suppress-connect-headers", "--globoff"])
        .args(["--proto", &format!("={}", address.scheme())])
        .args(["--url", address.as_str()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    curl.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = curl.spawn().map_err(|_| Problem::NoCurl)?;
    let out = child.stdout.take().ok_or(Problem::NoCurl)?;
    Ok((child, BufReader::new(out)))
}

/// The system's own copy, by its full path: never one that PATH finds first.
fn program() -> PathBuf {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
        }
        let mut dir = [0u16; 260];
        // SAFETY: the buffer is ours and its length is passed with it.
        let n = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
        PathBuf::from(String::from_utf16_lossy(&dir[..n.min(dir.len())])).join("curl.exe")
    }
    #[cfg(not(windows))]
    PathBuf::from("/usr/bin/curl")
}

struct Head {
    status: u16,
    location: Option<String>,
    length: Option<u64>,
}

/// The answer's first lines, up to the empty one before the file itself.
async fn read_head(out: &mut (impl AsyncBufRead + Unpin)) -> std::io::Result<Head> {
    let mut out = out.take(MAX_HEAD);
    loop {
        let status = read_line(&mut out).await?;
        let status = status.split(' ').nth(1).and_then(|s| s.parse().ok());
        let mut head = Head {
            status: status.ok_or(std::io::ErrorKind::InvalidData)?,
            location: None,
            length: None,
        };
        loop {
            let line = read_line(&mut out).await?;
            if line.is_empty() {
                break;
            }
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            match name.to_ascii_lowercase().as_str() {
                "location" => head.location = Some(value.trim().to_owned()),
                "content-length" => head.length = value.trim().parse().ok(),
                _ => {}
            }
        }
        // "100 Continue" and the like come before the real answer.
        if head.status >= 200 {
            return Ok(head);
        }
    }
}

async fn read_line(out: &mut (impl AsyncBufRead + Unpin)) -> std::io::Result<String> {
    let mut line = String::new();
    if out.read_line(&mut line).await? == 0 {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    Ok(line.trim_end_matches(['\r', '\n']).to_owned())
}
