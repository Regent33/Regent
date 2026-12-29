use super::*;
use NativeStatus::{Missing, Ready as NativeReady};
use OwnerSetting::{PreferNative, SandboxOff, UseVm};
use SessionTrust::{ChatPlatform, Local};
use VmStatus::{NotSetUp, Ready as VmReady, Unavailable};

fn vm_gone() -> VmStatus {
    Unavailable("no /dev/kvm".into())
}
fn no_bwrap() -> NativeStatus {
    Missing("install bubblewrap".into())
}

/// name, session, VM status, native status, owner's setting, expected tier
/// (`None` = refused).
type Row = (
    &'static str,
    SessionTrust,
    VmStatus,
    NativeStatus,
    OwnerSetting,
    Option<Tier>,
);

/// One row per case of the SPEC §H table, plus the owner's two switches.
#[test]
fn the_spec_table() {
    let rows: Vec<Row> = vec![
        // Chat platform: VM when ready, else native, else refuse.
        (
            "chat, vm ready",
            ChatPlatform,
            VmReady,
            NativeReady,
            UseVm,
            Some(Tier::Vm),
        ),
        (
            "chat, vm ready, no native",
            ChatPlatform,
            VmReady,
            no_bwrap(),
            UseVm,
            Some(Tier::Vm),
        ),
        // Never the no-admin native tier (owner, 2026-11-23): it runs as the
        // owner's user, so it can't keep the vault, DPAPI or the network.
        (
            "chat, vm not set up",
            ChatPlatform,
            NotSetUp,
            NativeReady,
            UseVm,
            None,
        ),
        (
            "chat, vm broken",
            ChatPlatform,
            vm_gone(),
            NativeReady,
            UseVm,
            None,
        ),
        (
            "chat, nothing",
            ChatPlatform,
            vm_gone(),
            no_bwrap(),
            UseVm,
            None,
        ),
        (
            "chat, vm not set up, no native",
            ChatPlatform,
            NotSetUp,
            no_bwrap(),
            UseVm,
            None,
        ),
        // The owner's local session.
        (
            "local, vm ready",
            Local,
            VmReady,
            NativeReady,
            UseVm,
            Some(Tier::Vm),
        ),
        (
            "local, vm broken",
            Local,
            vm_gone(),
            NativeReady,
            UseVm,
            Some(Tier::Native),
        ),
        ("local, nothing", Local, vm_gone(), no_bwrap(), UseVm, None),
        // The owner switched their local sessions to native.
        (
            "local prefers native",
            Local,
            VmReady,
            NativeReady,
            PreferNative,
            Some(Tier::Native),
        ),
        (
            "local prefers native, none",
            Local,
            VmReady,
            no_bwrap(),
            PreferNative,
            Some(Tier::Vm),
        ),
        (
            "local prefers native, nothing",
            Local,
            vm_gone(),
            no_bwrap(),
            PreferNative,
            None,
        ),
        // The owner switched the sandbox off.
        (
            "local, sandbox off",
            Local,
            VmReady,
            NativeReady,
            SandboxOff,
            Some(Tier::Host),
        ),
        (
            "local, sandbox off, nothing",
            Local,
            vm_gone(),
            no_bwrap(),
            SandboxOff,
            Some(Tier::Host),
        ),
        // Chat sessions cannot take either switch.
        (
            "chat, sandbox off",
            ChatPlatform,
            VmReady,
            NativeReady,
            SandboxOff,
            Some(Tier::Vm),
        ),
        (
            "chat, sandbox off, nothing",
            ChatPlatform,
            vm_gone(),
            no_bwrap(),
            SandboxOff,
            None,
        ),
        (
            "chat prefers native",
            ChatPlatform,
            VmReady,
            NativeReady,
            PreferNative,
            Some(Tier::Vm),
        ),
        (
            "chat prefers native, vm gone",
            ChatPlatform,
            vm_gone(),
            NativeReady,
            PreferNative,
            None,
        ),
    ];
    for (name, trust, vm, native, owner, want) in rows {
        let got = pick(trust, &vm, &native, owner).ok();
        assert_eq!(got, want, "{name}");
    }
}

#[test]
fn a_chat_session_never_gets_the_host_on_any_input() {
    let vms = [VmReady, NotSetUp, vm_gone()];
    let natives = [NativeReady, no_bwrap()];
    let owners = [UseVm, PreferNative, SandboxOff];
    for vm in &vms {
        for native in &natives {
            for owner in owners {
                let got = pick(ChatPlatform, vm, native, owner);
                assert_ne!(got, Ok(Tier::Host), "{vm:?} {native:?} {owner:?}");
            }
        }
    }
}

#[test]
fn only_a_local_session_with_the_sandbox_off_gets_the_host() {
    let vms = [VmReady, NotSetUp, vm_gone()];
    let natives = [NativeReady, no_bwrap()];
    for vm in &vms {
        for native in &natives {
            for owner in [UseVm, PreferNative] {
                let got = pick(Local, vm, native, owner);
                assert_ne!(got, Ok(Tier::Host), "{vm:?} {native:?} {owner:?}");
            }
        }
    }
}

#[test]
fn a_refusal_names_why_each_tier_is_out() {
    let r = pick(Local, &vm_gone(), &no_bwrap(), UseVm).unwrap_err();
    let text = r.to_string();
    assert!(text.contains("no /dev/kvm"), "{text}");
    assert!(text.contains("install bubblewrap"), "{text}");
    let r = pick(Local, &NotSetUp, &no_bwrap(), UseVm).unwrap_err();
    assert!(r.to_string().contains("not set up"), "{r}");
}

#[test]
fn a_chat_session_never_gets_the_native_tier_on_any_input() {
    for vm in [VmReady, NotSetUp, vm_gone()] {
        for owner in [UseVm, PreferNative, SandboxOff] {
            let got = pick(ChatPlatform, &vm, &NativeReady, owner);
            assert!(
                matches!(got, Ok(Tier::Vm) | Err(_)),
                "{vm:?} {owner:?}: {got:?}"
            );
        }
    }
}

#[test]
fn a_refused_chat_says_why_in_plain_words() {
    let r = pick(ChatPlatform, &vm_gone(), &NativeReady, UseVm).unwrap_err();
    let text = r.to_string();
    assert!(!text.contains("Windows user"), "{text}");
    for needle in ["no /dev/kvm", "VM", "own folder"] {
        assert!(text.contains(needle), "missing {needle:?}: {text}");
    }
}
