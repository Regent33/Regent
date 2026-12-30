//! How much memory this computer has.

/// Total memory in GB, or `None` where the system doesn't say.
pub fn total_gb() -> Option<f64> {
    Some(total_bytes()? as f64 / (1u64 << 30) as f64)
}

#[cfg(windows)]
fn total_bytes() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is a live MEMORYSTATUSEX with its length set.
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullTotalPhys)
}

#[cfg(target_os = "linux")]
fn total_bytes() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
    let kb: u64 = line.split_whitespace().next()?.parse().ok()?;
    Some(kb * 1024)
}

#[cfg(target_os = "macos")]
fn total_bytes() -> Option<u64> {
    let mut ask = std::process::Command::new("/usr/sbin/sysctl");
    let out = ask.args(["-n", "hw.memsize"]).output().ok()?;
    String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn total_bytes() -> Option<u64> {
    None
}

#[test]
fn this_computer_says_how_much_memory_it_has() {
    let gb = total_gb().expect("known on Windows, Linux and macOS");
    assert!((0.5..100_000.0).contains(&gb), "{gb}");
}
