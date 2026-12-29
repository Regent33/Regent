//! Spawn helpers shared by the browser and ffmpeg children.

/// Reads what a child writes to its error pipe until it ends, and keeps the
/// last of it. Unread, a damaged clip's thousands of complaints fill the pipe
/// and the child waits for ever.
pub(crate) fn last_words(child: &mut std::process::Child) -> std::thread::JoinHandle<String> {
    use std::io::Read as _;
    let from = child.stderr.take();
    std::thread::spawn(move || {
        let (mut buf, mut last) = ([0u8; 4096], Vec::new());
        let Some(mut from) = from else {
            return String::new();
        };
        while let Ok(n @ 1..) = from.read(&mut buf) {
            last.extend_from_slice(&buf[..n]);
            last.drain(..last.len().saturating_sub(2000));
        }
        String::from_utf8_lossy(&last).trim().to_owned()
    })
}

/// Removes a file or folder a child process just let go of. Windows keeps a
/// file locked until every process holding it has exited, which for Chrome's
/// helpers is a moment after the browser itself, so this retries briefly.
pub(crate) fn remove_soon(path: &std::path::Path) {
    for _ in 0..10 {
        let gone = if path.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        };
        if gone.is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
