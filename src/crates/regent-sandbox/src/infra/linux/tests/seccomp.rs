//! The seccomp filter, run through a small classic-BPF evaluator on every
//! OS. The live Linux probes prove the kernel agrees.

use super::*;

const AF_INET: u64 = 2;
const AF_INET6: u64 = 10;
const AF_NETLINK: u64 = 16;

/// What the kernel would do with one syscall: the filter's return value.
fn verdict(prog: &[Insn], arch: u32, nr: u32, arg0: u64) -> u32 {
    // struct seccomp_data, little-endian: nr, arch, ip, args[6].
    let mut data = [0u8; 64];
    data[0..4].copy_from_slice(&nr.to_le_bytes());
    data[4..8].copy_from_slice(&arch.to_le_bytes());
    data[16..24].copy_from_slice(&arg0.to_le_bytes());
    let (mut acc, mut pc) = (0u32, 0usize);
    loop {
        let i = prog[pc];
        pc += 1;
        match i.code {
            LD_ABS => {
                let at = i.k as usize;
                acc = u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
            }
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

fn each_arch() -> [Arch; 2] {
    [X86_64, AARCH64]
}

#[test]
fn unix_sockets_are_refused_and_ip_and_netlink_are_allowed() {
    for arch in each_arch() {
        let prog = program(arch);
        let socket = |domain| verdict(&prog, arch.audit, arch.socket, domain);
        assert_eq!(socket(AF_UNIX), RET_EPERM, "{arch:?}");
        for domain in [AF_INET, AF_INET6, AF_NETLINK] {
            assert_eq!(socket(domain), RET_ALLOW, "{arch:?} domain {domain}");
        }
        // Only the low 32 bits are the `int` the kernel reads.
        assert_eq!(socket((7 << 32) | AF_UNIX), RET_EPERM, "{arch:?}");
    }
}

#[test]
fn io_uring_which_opens_sockets_without_socket_is_refused() {
    for arch in each_arch() {
        let prog = program(arch);
        for nr in IO_URING {
            assert_eq!(
                verdict(&prog, arch.audit, nr, 0),
                RET_EPERM,
                "{arch:?} {nr}"
            );
        }
        for nr in [IO_URING[0] - 1, IO_URING[2] + 1, 0, 1, 59] {
            assert_eq!(
                verdict(&prog, arch.audit, nr, 0),
                RET_ALLOW,
                "{arch:?} {nr}"
            );
        }
    }
}

#[test]
fn another_abi_is_killed_so_it_cannot_reach_socket_by_another_number() {
    // i386 on x86-64 (`int 0x80`), 32-bit ARM on ARM64, and x32 numbers.
    let x = program(X86_64);
    assert_eq!(verdict(&x, 0x4000_0003, 359, AF_UNIX), RET_KILL);
    assert_eq!(
        verdict(&x, X86_64.audit, 0x4000_0000 | 41, AF_UNIX),
        RET_KILL
    );
    let a = program(AARCH64);
    assert_eq!(verdict(&a, 0x4000_0028, 281, AF_UNIX), RET_KILL);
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
    for arch in each_arch() {
        let prog = program(arch);
        for domain in [40u64, (7 << 32) | 40] {
            assert_eq!(
                verdict(&prog, arch.audit, arch.socket, domain),
                RET_EPERM,
                "{arch:?}"
            );
        }
    }
}
