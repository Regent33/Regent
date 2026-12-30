//! Which tier a session's commands run in (SPEC §H, "Which tier runs when").
//! Pure: the caller reads the statuses and the owner's setting, this decides.

use super::vm::VmStatus;
use std::fmt;

/// Who is behind the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionTrust {
    /// The owner, at their own machine.
    Local,
    /// A chat platform, a webhook or anyone else outside: never unsandboxed.
    ChatPlatform,
}

/// The owner's choice for their own local sessions (Settings, Security).
/// Chat-platform sessions ignore it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OwnerSetting {
    /// The default: the VM tier, then the native tier.
    #[default]
    UseVm,
    /// The native tier first, the VM tier if the native one is missing.
    PreferNative,
    /// The sandbox is off: local sessions run on the host.
    SandboxOff,
}

/// Whether the host's own OS mechanism (Seatbelt, bubblewrap, a restricted
/// token) can run a command here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeStatus {
    Ready,
    /// Missing; the text is the install hint.
    Missing(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Vm,
    Native,
    /// No sandbox. Only the owner's local sessions, only when they switched it off.
    Host,
}

/// Why no tier could run the command, with the hints to fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refusal {}

/// The owner's sessions: VM, then native, then refuse; the host only when the
/// owner switched the sandbox off. A chat-platform session takes the VM tier
/// or is refused: never the no-admin native tier, which runs as the owner's
/// Windows user and so can't keep Credential Manager, DPAPI or the network
/// from it (owner, 2026-11-23; sandbox critic C4). A tier that is not ready is
/// skipped, never replaced by the bare host.
// The Windows full tier (Task 5, a separate user) joins the chat order.
pub fn pick(
    trust: SessionTrust,
    vm: &VmStatus,
    native: &NativeStatus,
    owner: OwnerSetting,
) -> Result<Tier, Refusal> {
    let vm_why = match vm {
        VmStatus::Ready => "ready".to_string(),
        VmStatus::NotSetUp => "the VM sandbox is not set up".to_string(),
        VmStatus::Unavailable(why) => why.clone(),
    };
    let order: &[Tier] = match (trust, owner) {
        (SessionTrust::ChatPlatform, _) => &[Tier::Vm],
        (SessionTrust::Local, OwnerSetting::SandboxOff) => return Ok(Tier::Host),
        (SessionTrust::Local, OwnerSetting::PreferNative) => &[Tier::Native, Tier::Vm],
        (SessionTrust::Local, OwnerSetting::UseVm) => &[Tier::Vm, Tier::Native],
    };
    let ready = |tier: &Tier| match tier {
        Tier::Vm => *vm == VmStatus::Ready,
        _ => *native == NativeStatus::Ready,
    };
    if let Some(tier) = order.iter().find(|t| ready(t)) {
        return Ok(*tier);
    }
    if trust == SessionTrust::ChatPlatform {
        return Err(Refusal(format!(
            "This chat's commands run only in the VM sandbox, and it isn't ready ({vm_why}), so \
             the command was not run. This chat cannot use the native tier or the host. \
             File tools still work in the chat's own folder."
        )));
    }
    let native_why = match native {
        NativeStatus::Ready => "ready".to_string(),
        NativeStatus::Missing(hint) => hint.clone(),
    };
    Err(Refusal(format!(
        "No sandbox is ready, so the command was not run (a command is never run unsandboxed \
         unless the owner turned the sandbox off for their own sessions). VM tier: {vm_why}. \
         Native tier: {native_why}."
    )))
}

#[cfg(test)]
#[path = "tests/tier.rs"]
mod tests;
