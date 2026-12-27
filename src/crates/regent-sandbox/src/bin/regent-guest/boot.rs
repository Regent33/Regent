//! Boot only in a dedicated HCS VM. Publish the channel after all isolation
//! prerequisites are ready, including a functional cgroup kill interface.
use regent_sandbox::domain::vm::{CHANNEL_PORT, GUEST_PROXY_PORT, WORK_SHARE};
use regent_sandbox::infra::windows::vm_doc::PLAN9_PORT;
use std::ffi::CString;
use std::fs::{self, File};
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::Command;

pub const GROUPS: &str = "/sys/fs/cgroup";

fn connect(port: u32) -> io::Result<File> {
    // SAFETY: the socket descriptor is checked before taking sole ownership.
    let fd = unsafe { libc::socket(libc::AF_VSOCK, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the descriptor was just allocated and is unique.
    let socket = unsafe { File::from_raw_fd(fd) };
    // SAFETY: sockaddr_vm consists of integers plus zeroed reserved space.
    let mut addr: libc::sockaddr_vm = unsafe { std::mem::zeroed() };
    addr.svm_family = libc::AF_VSOCK as _;
    addr.svm_port = port;
    addr.svm_cid = libc::VMADDR_CID_HOST;
    // SAFETY: the address and socket remain valid through connect.
    if unsafe {
        libc::connect(
            fd,
            (&raw const addr).cast(),
            std::mem::size_of_val(&addr) as _,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(socket)
}

fn mount(source: &str, path: &str, kind: &str, flags: libc::c_ulong, opts: &str) -> io::Result<()> {
    let (source, path, kind, opts) = (
        CString::new(source)?,
        CString::new(path)?,
        CString::new(kind)?,
        CString::new(opts)?,
    );
    // SAFETY: all four NUL-terminated strings outlive the syscall.
    let rc = unsafe {
        libc::mount(
            source.as_ptr(),
            path.as_ptr(),
            kind.as_ptr(),
            flags,
            opts.as_ptr().cast(),
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn share(name: &str) -> io::Result<()> {
    let socket = connect(PLAN9_PORT)?;
    let fd = socket.as_raw_fd();
    let opts = format!(
        "trans=fd,rfdno={fd},wfdno={fd},msize=65536,aname={name},access=any,dfltuid=1000,dfltgid=1000"
    );
    mount(
        name,
        &format!("/{name}"),
        "9p",
        libc::MS_NODEV | libc::MS_NOSUID,
        &opts,
    )
}

/// PID 1 sees a single controller and a whole, session-private scratch
/// device. Never format an existing filesystem. Idle boots must mount the
/// original volume as-is or refuse the session.
fn scratch() -> io::Result<()> {
    use regent_sandbox::domain::vm::SCRATCH_BYTES;
    use std::io::Read;
    use std::time::{Duration, Instant};
    let cmdline = fs::read_to_string("/proc/cmdline")?;
    let fresh = cmdline
        .split_ascii_whitespace()
        .any(|k| k == "regent.scratch=new");
    let limit = Instant::now() + Duration::from_secs(5);
    let device = "/dev/sda";
    let mut block = loop {
        match File::open(device) {
            Ok(f) => break f,
            Err(e) if e.kind() == io::ErrorKind::NotFound && Instant::now() < limit => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(e),
        }
    };
    let sectors = fs::read_to_string("/sys/block/sda/size")?;
    if sectors.trim().parse::<u64>().ok() != Some(SCRATCH_BYTES / 512)
        || std::path::Path::new("/sys/block/sdb").exists()
        || std::path::Path::new("/sys/block/sda/sda1").exists()
    {
        return Err(io::Error::other("unexpected scratch device layout"));
    }
    if fresh {
        let mut sector = [0; 512];
        block.read_exact(&mut sector)?;
        if sector != [0; 512] {
            return Err(io::Error::other("scratch device is not blank"));
        }
        let status = Command::new("/bin/busybox")
            .env_clear()
            .args(["mkfs.vfat", device])
            .status()?;
        if !status.success() {
            return Err(io::Error::other("cannot initialize scratch device"));
        }
    }
    mount(
        device,
        "/tmp",
        "vfat",
        libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC | libc::MS_SYNCHRONOUS,
        "uid=1000,gid=1000,fmask=0177,dmask=0077",
    )
}

pub fn prepare() -> io::Result<(File, TcpListener)> {
    let flags = libc::MS_NOEXEC | libc::MS_NOSUID;
    mount("proc", "/proc", "proc", flags | libc::MS_NODEV, "")?;
    if !fs::read_to_string("/proc/cmdline")?
        .split_whitespace()
        .any(|word| word == "regent.guest=1")
    {
        return Err(io::Error::other("missing guest boot marker"));
    }
    mount("sysfs", "/sys", "sysfs", flags | libc::MS_NODEV, "")?;
    mount("devtmpfs", "/dev", "devtmpfs", flags, "")?;
    mount("cgroup2", GROUPS, "cgroup2", flags | libc::MS_NODEV, "")?;
    fs::create_dir("/sys/fs/cgroup/verify")?;
    fs::write("/sys/fs/cgroup/verify/cgroup.kill", b"1")?;
    fs::remove_dir("/sys/fs/cgroup/verify")?;
    for interface in fs::read_dir("/sys/class/net")? {
        if interface?.file_name() != "lo" {
            return Err(io::Error::other("unexpected guest network interface"));
        }
    }
    let result = Command::new("/bin/busybox")
        .env_clear()
        .args(["ip", "link", "set", "lo", "up"])
        .status()?;
    if !result.success() {
        return Err(io::Error::other("guest loopback unavailable"));
    }
    share(WORK_SHARE)?;
    scratch()?;
    let proxy = TcpListener::bind((Ipv4Addr::LOCALHOST, GUEST_PROXY_PORT))?;
    Ok((connect(CHANNEL_PORT)?, proxy))
}
