//! The seccomp filter, run through a small classic-BPF evaluator on every
//! OS. The live Linux probes prove the kernel agrees.

use super::*;

const AF_INET: u64 = 2;
const AF_INET6: u64 = 10;
const AF_NETLINK: u64 = 16;
const SOCK_DGRAM: u64 = 2;
/// `SOCK_NONBLOCK | SOCK_CLOEXEC`, as most programs add them.
const FLAGS: u64 = 0x80800;

/// What the kernel would do with one syscall: the filter's return value.
fn verdict(prog: &[Insn], arch: u32, nr: u32, args: [u64; 2]) -> u32 {
    // struct seccomp_data, little-endian: nr, arch, ip, args[6].
    let mut data = [0u8; 64];
    data[0..4].copy_from_slice(&nr.to_le_bytes());
    data[4..8].copy_from_slice(&arch.to_le_bytes());
    data[16..24].copy_from_slice(&args[0].to_le_bytes());
    data[24..32].copy_from_slice(&args[1].to_le_bytes());
    let (mut acc, mut pc) = (0u32, 0usize);
    loop {
        let i = prog[pc];
        pc += 1;
        match i.code {
            LD_ABS => {
                let at = i.k as usize;
                acc = u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
            }
            AND => acc &= i.k,
            JEQ | JGE | JGT => {
                let taken = match i.code {
                    JEQ => acc == i.k,
                    JGE => acc >= i.k,
                    _ => acc > i.k,
                };
                pc += usize::from(if taken { i.jt } else { i.jf });
            }
            RET => return i.k,
            other => panic!("unexpected opcode {other:#x}"),
        }
    }
}

/// Every filter there is.
fn each() -> impl Iterator<Item = (Arch, Sockets, Vec<Insn>)> {
    let ways = [Sockets::Asked, Sockets::Closed];
    let each = [X86_64, AARCH64]
        .into_iter()
        .flat_map(move |a| ways.map(|s| (a, s)));
    each.map(|(arch, sockets)| (arch, sockets, program(arch, sockets)))
}

#[test]
fn unix_sockets_are_asked_about_or_refused_and_ip_and_netlink_are_allowed() {
    for (arch, sockets, prog) in each() {
        let call = |nr, domain, kind| verdict(&prog, arch.audit, nr, [domain, kind]);
        let (unix, connect) = match sockets {
            Sockets::Asked => (RET_ALLOW, RET_ASK),
            Sockets::Closed => (RET_EPERM, RET_ALLOW),
        };
        for kind in [u64::from(SOCK_STREAM), u64::from(SOCK_SEQPACKET) | FLAGS] {
            assert_eq!(call(arch.socket, AF_UNIX, kind), unix, "{arch:?} {kind}");
            // Only the low 32 bits are the `int` the kernel reads.
            assert_eq!(call(arch.socket, (7 << 32) | AF_UNIX, kind), unix);
            assert_eq!(call(arch.socketpair, AF_UNIX, kind), RET_ALLOW, "{arch:?}");
        }
        assert_eq!(call(arch.connect, 3, 0), connect, "{arch:?} {sockets:?}");
        for domain in [AF_INET, AF_INET6, AF_NETLINK] {
            let made = call(arch.socket, domain, SOCK_DGRAM);
            assert_eq!(made, RET_ALLOW, "{arch:?} domain {domain}");
        }
    }
}

/// They send to a name without `connect`, and `SOCK_RAW` makes one too.
#[test]
fn no_unix_datagram_socket_is_made_in_any_way() {
    for (arch, sockets, prog) in each() {
        for kind in [0, SOCK_DGRAM, SOCK_DGRAM | FLAGS, 3, 4, 6, 10] {
            for nr in [arch.socket, arch.socketpair] {
                let made = verdict(&prog, arch.audit, nr, [AF_UNIX, kind]);
                assert_eq!(made, RET_EPERM, "{arch:?} {sockets:?} {nr} {kind}");
            }
        }
    }
}

#[test]
fn io_uring_and_the_kernels_keyring_are_refused_and_their_neighbours_are_not() {
    for (arch, _, prog) in each() {
        let call = |nr| verdict(&prog, arch.audit, nr, [0, 0]);
        for nr in IO_URING.into_iter().chain(arch.keys) {
            assert_eq!(call(nr), RET_EPERM, "{arch:?} {nr}");
        }
        let beside = [
            IO_URING[0] - 1,
            IO_URING[2] + 1,
            arch.keys[0] - 1,
            arch.keys[2] + 1,
            0,
            1,
            59,
        ];
        for nr in beside {
            assert_eq!(call(nr), RET_ALLOW, "{arch:?} {nr}");
        }
    }
}

#[test]
fn another_abi_is_killed_so_it_cannot_reach_socket_by_another_number() {
    // i386 on x86-64 (`int 0x80`), 32-bit ARM on ARM64, and x32 numbers.
    for (arch, _, prog) in each() {
        let call = |audit, nr| verdict(&prog, audit, nr, [AF_UNIX, 1]);
        assert_eq!(call(0x4000_0003, 359), RET_KILL);
        assert_eq!(call(0x4000_0028, 281), RET_KILL);
        assert_eq!(call(arch.audit, 0x4000_0000 | 41), RET_KILL);
    }
}

#[test]
fn this_build_knows_its_own_arch() {
    if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
        assert!(NATIVE.is_some());
    }
}

#[test]
fn command_cannot_open_the_virtual_machine_transport() {
    // Linux AF_VSOCK is reserved for the trusted guest bridge.
    for (arch, _, prog) in each() {
        for domain in [40u64, (7 << 32) | 40] {
            let made = verdict(&prog, arch.audit, arch.socket, [domain, 1]);
            assert_eq!(made, RET_EPERM, "{arch:?}");
        }
    }
}
