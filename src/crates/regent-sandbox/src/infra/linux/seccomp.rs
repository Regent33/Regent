//! The seccomp filter the bridge puts on the command (Linux tier). A new
//! network namespace cuts the network, but not Unix sockets with a name in
//! the filesystem: the session bus (`systemd-run --user`), tmux, ssh-agent,
//! Docker's socket would each run code outside the sandbox. Two ways:
//! - [`Sockets::Asked`]: a command makes Unix sockets (Python's process pools,
//!   `tsx` and Postgres need them), and each `connect` is made by the bridge,
//!   which looks where it leads (`connects.rs`).
//! - [`Sockets::Closed`], where the bridge can't be asked, and in a virtual
//!   machine: `socket(AF_UNIX, ..)` fails with EPERM.
//!
//! Datagram ones are refused either way: they reach a name without `connect`.
//! So is `io_uring`, which opens sockets without these calls. Another ABI
//! (i386, x32, 32-bit ARM) would reach them by other numbers, so a call
//! through one kills the process. Abstract Unix sockets belong to the network
//! namespace, which is new; `socketpair` connects only to itself.
//!
//! The kernel's keyring belongs to the login, in no namespace, and may hold
//! its keys: closed. So is AF_VSOCK, a virtual machine's line to its host.
//!
//! Classic BPF, built here so every OS tests it; the bridge installs it.

/// One classic-BPF instruction (`struct sock_filter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insn {
    pub code: u16,
    pub jt: u8,
    pub jf: u8,
    pub k: u32,
}

/// A CPU's audit arch and the numbers of its syscalls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arch {
    pub audit: u32,
    pub socket: u32,
    pub connect: u32,
    pub socketpair: u32,
    /// `add_key`, `request_key`, `keyctl`: one after the other everywhere.
    pub keys: [u32; 3],
}

pub const X86_64: Arch = Arch {
    audit: 0xC000_003E,
    socket: 41,
    connect: 42,
    socketpair: 53,
    keys: [248, 249, 250],
};
pub const AARCH64: Arch = Arch {
    audit: 0xC000_00B7,
    socket: 198,
    connect: 203,
    socketpair: 199,
    keys: [217, 218, 219],
};

/// This build's arch; `None` on a CPU the filter doesn't know, where the
/// tier refuses rather than run without it.
pub const NATIVE: Option<Arch> = if cfg!(all(target_arch = "x86_64", target_endian = "little")) {
    Some(X86_64)
} else if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
    Some(AARCH64)
} else {
    None
};

/// What becomes of a command's Unix sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sockets {
    Asked,
    Closed,
}

pub const AF_UNIX: u64 = 1;
const AF_VSOCK: u32 = 40;
/// The two kinds that must `connect` first. The rest is flags.
pub const SOCK_STREAM: u32 = 1;
pub const SOCK_SEQPACKET: u32 = 5;
const SOCK_KIND: u32 = 0xF;
/// `io_uring_setup`, `_enter`, `_register`: the same on every arch.
pub const IO_URING: [u32; 3] = [425, 426, 427];
/// x32 numbers carry this bit (x86-64 only; no other arch has numbers this
/// high).
const X32_BIT: u32 = 0x4000_0000;

pub const LD_ABS: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
pub const AND: u16 = 0x54; // BPF_ALU | BPF_AND | BPF_K
pub const JEQ: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
pub const JGE: u16 = 0x35;
pub const JGT: u16 = 0x25;
pub const RET: u16 = 0x06; // BPF_RET | BPF_K
pub const RET_ALLOW: u32 = 0x7FFF_0000;
pub const RET_ASK: u32 = 0x7FC0_0000; // SECCOMP_RET_USER_NOTIF
pub const RET_EPERM: u32 = 0x0005_0001; // SECCOMP_RET_ERRNO | EPERM
pub const RET_KILL: u32 = 0x8000_0000; // SECCOMP_RET_KILL_PROCESS

/// Offsets in `struct seccomp_data`; an argument's low half on little-endian.
const NR: u32 = 0;
const ARCH: u32 = 4;
const ARG0: u32 = 16;
const ARG1: u32 = 24;

/// The lines a jump ends at.
const PAIR: u8 = 12;
const SOCKET: u8 = 19;
const ALLOW: u8 = 22;
const EPERM: u8 = 23;
const KILL: u8 = 24;
const ASK: u8 = 25;

/// The filter for `arch`.
pub fn program(arch: Arch, sockets: Sockets) -> Vec<Insn> {
    let (connect, socket) = match sockets {
        Sockets::Asked => (ASK, PAIR),
        Sockets::Closed => (ALLOW, SOCKET),
    };
    let [first_key, _, last_key] = arch.keys;
    // Each jump names the line it goes to: if so, if not.
    let lines = [
        /* 0 */ (LD_ABS, ARCH, 0, 0),
        /* 1 */ (JEQ, arch.audit, 3, 2),
        /* 2 */ (RET, RET_KILL, 0, 0),
        /* 3 */ (LD_ABS, NR, 0, 0),
        /* 4 */ (JGE, X32_BIT, KILL, 5),
        /* 5 */ (JGE, IO_URING[0], 6, 7),
        /* 6 */ (JGT, IO_URING[2], ALLOW, EPERM),
        /* 7 */ (JGE, first_key, 8, 9),
        /* 8 */ (JGT, last_key, ALLOW, EPERM),
        /* 9 */ (JEQ, arch.connect, connect, 10),
        /* 10 */ (JEQ, arch.socketpair, PAIR, 11),
        /* 11 */ (JEQ, arch.socket, socket, ALLOW),
        /* 12 */ (LD_ABS, ARG0, 0, 0),
        /* 13 */ (JEQ, AF_VSOCK, EPERM, 14),
        /* 14 */ (JEQ, AF_UNIX as u32, 15, ALLOW),
        /* 15 */ (LD_ABS, ARG1, 0, 0),
        /* 16 */ (AND, SOCK_KIND, 0, 0),
        /* 17 */ (JEQ, SOCK_STREAM, ALLOW, 18),
        /* 18 */ (JEQ, SOCK_SEQPACKET, ALLOW, EPERM),
        /* 19 */ (LD_ABS, ARG0, 0, 0),
        /* 20 */ (JEQ, AF_VSOCK, EPERM, 21),
        /* 21 */ (JEQ, AF_UNIX as u32, EPERM, ALLOW),
        /* 22 */ (RET, RET_ALLOW, 0, 0),
        /* 23 */ (RET, RET_EPERM, 0, 0),
        /* 24 */ (RET, RET_KILL, 0, 0),
        /* 25 */ (RET, RET_ASK, 0, 0),
    ];
    let insn = |(at, (code, k, yes, no)): (usize, (u16, u32, u8, u8))| {
        // The kernel counts the lines skipped.
        let skip = |to: u8| to.saturating_sub(at as u8 + 1);
        Insn {
            code,
            jt: skip(yes),
            jf: skip(no),
            k,
        }
    };
    lines.into_iter().enumerate().map(insn).collect()
}

/// Prepare before fork. Installing the filter in the child requires no allocations.
#[cfg(target_os = "linux")]
pub struct CommandFilter(Vec<libc::sock_filter>);

#[cfg(target_os = "linux")]
impl CommandFilter {
    /// Without Unix sockets.
    pub fn new() -> std::io::Result<Self> {
        Self::with(Sockets::Closed)
    }

    fn with(sockets: Sockets) -> std::io::Result<Self> {
        let arch =
            NATIVE.ok_or_else(|| std::io::Error::other("unsupported seccomp architecture"))?;
        let insn = |i: Insn| libc::sock_filter {
            code: i.code,
            jt: i.jt,
            jf: i.jf,
            k: i.k,
        };
        Ok(Self(program(arch, sockets).into_iter().map(insn).collect()))
    }

    /// Apply only to the process that will run the untrusted command.
    pub fn install(&self) -> std::io::Result<()> {
        self.load(0).map(drop)
    }

    /// The filter that asks, on the calling thread and all it starts. Returns
    /// where the questions arrive.
    pub fn install_asking() -> std::io::Result<std::os::fd::OwnedFd> {
        use std::os::fd::FromRawFd;
        let filter = Self::with(Sockets::Asked)?;
        // A signal that only interrupts would have a `connect` made twice;
        // Linux 5.19 and later can wait. Before, it happens rarely.
        let (ask, wait) = (
            libc::SECCOMP_FILTER_FLAG_NEW_LISTENER,
            libc::SECCOMP_FILTER_FLAG_WAIT_KILLABLE_RECV,
        );
        let fd = filter.load(ask | wait).or_else(|_| filter.load(ask))?;
        // SAFETY: a new descriptor that nothing else owns.
        Ok(unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) })
    }

    fn load(&self, flags: libc::c_ulong) -> std::io::Result<i32> {
        let prog = libc::sock_fprog {
            len: self.0.len() as libc::c_ushort,
            filter: self.0.as_ptr().cast_mut(),
        };
        let (one, zero) = (1 as libc::c_ulong, 0 as libc::c_ulong);
        // SAFETY: both read a live filter program and widened integer arguments.
        let done = unsafe {
            match libc::prctl(libc::PR_SET_NO_NEW_PRIVS, one, zero, zero, zero) {
                0 => libc::syscall(
                    libc::SYS_seccomp,
                    libc::c_ulong::from(libc::SECCOMP_SET_MODE_FILTER),
                    flags,
                    &prog as *const libc::sock_fprog,
                ),
                _ => -1,
            }
        };
        match done {
            -1 => Err(std::io::Error::last_os_error()),
            fd => Ok(fd as i32),
        }
    }
}

#[cfg(test)]
#[path = "tests/seccomp.rs"]
mod tests;
