//! Linux PID 1 for the HCS utility VM. No command-line or host-shell mode.
#[cfg(target_os = "linux")]
mod boot;
#[cfg(target_os = "linux")]
mod commands;
#[cfg(any(target_os = "linux", test))]
mod policy;
#[cfg(target_os = "linux")]
mod proxy;
#[cfg(any(target_os = "linux", test))]
mod route;
#[cfg(target_os = "linux")]
mod runtime;

#[cfg(target_os = "linux")]
fn main() -> std::io::Result<()> {
    if std::process::id() != 1 || std::env::args_os().len() != 1 {
        return Err(std::io::Error::other(
            "regent-guest runs only as guest init",
        ));
    }
    let (channel, proxy) = boot::prepare()?;
    runtime::serve(channel, proxy)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("regent-guest is the Linux VM init process");
    std::process::exit(2);
}
