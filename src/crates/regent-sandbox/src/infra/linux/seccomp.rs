//! The seccomp filter the bridge puts on the command (Linux tier). A new
//! network namespace cuts the network, but not Unix sockets with a name in
//! the filesystem: the session bus (`systemd-run --user`), tmux, ssh-agent,
//! Docker's socket would each run code outside the sandbox. So the command
//! can't make a Unix socket at all: `socket(AF_UNIX, ..)` fails with EPERM,
//! and so does `io_uring`, which can open sockets without that call. Another
//! ABI (i386, x32, 32-bit ARM) would reach `socket` by another number, so a
//! call through one kills the process. Abstract Unix sockets belong to the
//! network namespace, which is new; `socketpair` connects only to itself.
//!
//! Commands also cannot open the VM transport. Only the trusted bridge
//! needs to communicate with the host over AF_VSOCK.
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

/// A CPU's audit arch and its `socket` syscall number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arch {
    pub audit: u32,
    pub socket: u32,
}

pub const X86_64: Arch = Arch {
    audit: 0xC000_003E,
    socket: 41,
};
pub const AARCH64: Arch = Arch {
    audit: 0xC000_00B7,
    socket: 198,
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

pub const AF_UNIX: u64 = 1;
const AF_VSOCK: u32 = 40;
/// `io_uring_setup`, `_enter`, `_register`: the same on every arch.
pub const IO_URING: [u32; 3] = [425, 426, 427];
/// x32 numbers carry this bit (x86-64 only; no other arch has numbers this
/// high).
const X32_BIT: u32 = 0x4000_0000;

pub const LD_ABS: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
pub const JEQ: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
pub const JGE: u16 = 0x35;
pub const JGT: u16 = 0x25;
pub const RET: u16 = 0x06; // BPF_RET | BPF_K
pub const RET_ALLOW: u32 = 0x7FFF_0000;
pub const RET_EPERM: u32 = 0x0005_0001; // SECCOMP_RET_ERRNO | EPERM
pub const RET_KILL: u32 = 0x8000_0000; // SECCOMP_RET_KILL_PROCESS

/// Offsets in `struct seccomp_data`; `args[0]`'s low half on little-endian.
const NR: u32 = 0;
const ARCH: u32 = 4;
const ARG0: u32 = 16;

const fn op(code: u16, k: u32, jt: u8, jf: u8) -> Insn {
    Insn { code, jt, jf, k }
}

/// The filter for `arch`. Jumps count instructions skipped.
pub fn program(arch: Arch) -> Vec<Insn> {
    vec![
        /* 0 */ op(LD_ABS, ARCH, 0, 0),
        /* 1 */ op(JEQ, arch.audit, 1, 0),
        /* 2 */ op(RET, RET_KILL, 0, 0),
        /* 3 */ op(LD_ABS, NR, 0, 0),
        /* 4 */ op(JGE, X32_BIT, 8, 0), // -> 13 kill
        /* 5 */ op(JEQ, arch.socket, 0, 3), // else -> 9
        /* 6 */ op(LD_ABS, ARG0, 0, 0),
        /* 7 */ op(JEQ, AF_UNIX as u32, 4, 0), // -> 12 eperm
        /* 8 */ op(JEQ, AF_VSOCK, 3, 2), // -> 12 eperm, else 11 allow
        /* 9 */ op(JGE, IO_URING[0], 0, 1), // below -> 11 allow
        /* 10 */ op(JGT, IO_URING[2], 0, 1), // above -> 11 allow, else 12
        /* 11 */ op(RET, RET_ALLOW, 0, 0),
        /* 12 */ op(RET, RET_EPERM, 0, 0),
        /* 13 */ op(RET, RET_KILL, 0, 0),
    ]
}

/// Prepare before fork. Installing the filter in the child requires no allocations.
#[cfg(target_os = "linux")]
pub struct CommandFilter(Vec<libc::sock_filter>);

#[cfg(target_os = "linux")]
impl CommandFilter {
    pub fn new() -> std::io::Result<Self> {
        let arch =
            NATIVE.ok_or_else(|| std::io::Error::other("unsupported seccomp architecture"))?;
        Ok(Self(
            program(arch)
                .into_iter()
                .map(|i| libc::sock_filter {
                    code: i.code,
                    jt: i.jt,
                    jf: i.jf,
                    k: i.k,
                })
                .collect(),
        ))
    }

    /// Apply only to the process that will run the untrusted command.
    pub fn install(&self) -> std::io::Result<()> {
        let prog = libc::sock_fprog {
            len: self.0.len() as libc::c_ushort,
            filter: self.0.as_ptr().cast_mut(),
        };
        let zero = 0 as libc::c_ulong;
        // SAFETY: prctl reads a live filter program and widened integer arguments.
        let ok = unsafe {
            libc::prctl(
                libc::PR_SET_NO_NEW_PRIVS,
                1 as libc::c_ulong,
                zero,
                zero,
                zero,
            ) == 0
                && libc::prctl(
                    libc::PR_SET_SECCOMP,
                    libc::SECCOMP_MODE_FILTER as libc::c_ulong,
                    &prog as *const libc::sock_fprog,
                    zero,
                    zero,
                ) == 0
        };
        if ok {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
}

#[cfg(test)]
#[path = "tests/seccomp.rs"]
mod tests;
