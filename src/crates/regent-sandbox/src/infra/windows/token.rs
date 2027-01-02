//! The sandbox token: the caller's own token, write-restricted to a synthetic
//! SID, with every privilege but traverse removed and the admin groups made
//! deny-only. A restricted copy of our own token needs no privilege to start
//! a process with.

#[cfg(doc)]
use super::spec::BUILDS;
use super::spec::{DISABLED_GROUPS, RESTRICTING_WELL_KNOWN};
use super::sys::{Handle, Local, Sid, ace, check, merged_acl};
use std::io;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::GENERIC_ALL;
use windows_sys::Win32::Security::Authorization::{ConvertSidToStringSidW, GRANT_ACCESS};
use windows_sys::Win32::Security::{
    CreateRestrictedToken, DISABLE_MAX_PRIVILEGE, GetLengthSid, GetTokenInformation,
    NO_INHERITANCE, PSID, SID_AND_ATTRIBUTES, SetTokenInformation, TOKEN_ADJUST_DEFAULT,
    TOKEN_ASSIGN_PRIMARY, TOKEN_DEFAULT_DACL, TOKEN_DUPLICATE, TOKEN_INFORMATION_CLASS,
    TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TOKEN_USER, TokenDefaultDacl, TokenIntegrityLevel,
    TokenUser, WRITE_RESTRICTED,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// A primary token for `CreateProcessAsUserW`. `workspace` is the SID the
/// writable folders are granted to; `own` names this sandbox alone, and only
/// it (with the user and SYSTEM) may write to what the sandbox's processes
/// create, so one sandbox can't open another's processes to start a child
/// under it or inject a thread (sandbox critic I3).
///
/// The logon SID is not a restricting SID (sandbox critic r2 I2): the
/// owner's window station and desktop grant it, so it let a sandbox write to
/// them and capture the screen. The sandbox's own desktop, on another
/// station, grants `own` instead (`desktop.rs`). It stays a normal group:
/// deny-only, it broke PowerShell (measured 2026-12-16).
///
/// `more`: restricting SIDs beside these: what keeps this one out of folders
/// (`apart.rs`), and [`BUILDS`] where it can't do harm.
pub(super) fn restricted(workspace: &Sid, own: &Sid, more: &[String]) -> io::Result<Handle> {
    let caller = own_token()?;
    let disabled = parse_all(DISABLED_GROUPS)?;
    let well_known = parse_all(RESTRICTING_WELL_KNOWN)?;
    let more = parse_all(more)?;
    let attr = |sid| SID_AND_ATTRIBUTES {
        Sid: sid,
        Attributes: 0,
    };
    let disable: Vec<_> = disabled.iter().map(|s| attr(s.as_psid())).collect();
    let mut restrict: Vec<_> = (well_known.iter().chain(&more))
        .map(|s| attr(s.as_psid()))
        .collect();
    restrict.extend([attr(workspace.as_psid()), attr(own.as_psid())]);
    let mut token = null_mut();
    // SAFETY: every array outlives the call; the token copies the SIDs.
    check(unsafe {
        CreateRestrictedToken(
            caller.0,
            DISABLE_MAX_PRIVILEGE | WRITE_RESTRICTED,
            disable.len() as u32,
            disable.as_ptr(),
            0,
            null(),
            restrict.len() as u32,
            restrict.as_ptr(),
            &mut token,
        )
    })?;
    let token = Handle(token);
    default_dacl(&caller, &token, own.as_psid())?;
    lower_to_low(&token)?;
    Ok(token)
}

/// winnt.h; windows-sys keeps it behind a feature we need nothing else from.
const SE_GROUP_INTEGRITY: u32 = 0x20;

/// Low integrity. Restricting SIDs are only checked for writes, so the
/// token alone can't refuse a read; at Low, a path labelled Medium with
/// no-read-up can't be read, while the owner (Medium) still reads it. It also
/// keeps the sandbox from writing into the owner's processes and HKCU, but for
/// what wears Low itself (`apart.rs`).
fn lower_to_low(token: &Handle) -> io::Result<()> {
    let low = Sid::parse("S-1-16-4096")?;
    let label = TOKEN_MANDATORY_LABEL {
        Label: SID_AND_ATTRIBUTES {
            Sid: low.as_psid(),
            Attributes: SE_GROUP_INTEGRITY,
        },
    };
    // SAFETY: the struct matches the class; the SID outlives the call.
    check(unsafe {
        SetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            (&raw const label).cast(),
            size_of::<TOKEN_MANDATORY_LABEL>() as u32 + GetLengthSid(low.as_psid()),
        )
    })
}

/// What the sandboxed processes create (their own process and thread, their
/// console) must be writable through a restricting SID too, or the console
/// host can't attach and the process dies in DLL init (0xC0000142), the fix
/// Chromium's sandbox makes. Only this sandbox's own SID is used: the logon
/// SID, shared by every sandbox, let one write into another's processes.
fn default_dacl(caller: &Handle, token: &Handle, own: PSID) -> io::Result<()> {
    let user = Info::of(caller, TokenUser)?;
    // SAFETY: TokenUser fills a TOKEN_USER.
    let user = unsafe { (*user.0.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let system = Sid::parse("S-1-5-18")?;
    let entries: Vec<_> = [user, system.as_psid(), own]
        .into_iter()
        .map(|sid| ace(sid, GENERIC_ALL, GRANT_ACCESS, NO_INHERITANCE))
        .collect();
    let acl = merged_acl(&entries, null())?;
    let dacl = TOKEN_DEFAULT_DACL {
        DefaultDacl: acl.0.cast(),
    };
    // SAFETY: the struct matches the class; the token copies the ACL.
    check(unsafe {
        SetTokenInformation(
            token.0,
            TokenDefaultDacl,
            (&raw const dacl).cast(),
            size_of::<TOKEN_DEFAULT_DACL>() as u32,
        )
    })
}

/// The owner's SID as `S-1-5-21-...` text (for an SDDL descriptor).
pub(super) fn user_sid() -> io::Result<String> {
    let user = Info::of(&own_token()?, TokenUser)?;
    // SAFETY: TokenUser fills a TOKEN_USER.
    let sid = unsafe { (*user.0.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let mut text = null_mut::<u16>();
    // SAFETY: a valid SID; the string is LocalAlloced for us.
    check(unsafe { ConvertSidToStringSidW(sid, &mut text) })?;
    let owned = Local(text.cast());
    // SAFETY: a NUL-terminated string, alive while `owned` is.
    let len = (0..).take_while(|&i| unsafe { *text.add(i) } != 0).count();
    // SAFETY: `len` UTF-16 units at `text`.
    let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) });
    drop(owned);
    Ok(s)
}

fn own_token() -> io::Result<Handle> {
    let access = TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT;
    let mut token = null_mut();
    // SAFETY: the pseudo-handle of our own process needs no closing.
    check(unsafe { OpenProcessToken(GetCurrentProcess(), access, &mut token) })?;
    Ok(Handle(token))
}

fn parse_all(sids: &[impl AsRef<str>]) -> io::Result<Vec<Sid>> {
    sids.iter().map(|s| Sid::parse(s.as_ref())).collect()
}

/// A `GetTokenInformation` result; the SIDs it holds point into it.
struct Info(Vec<u64>);

impl Info {
    fn of(token: &Handle, class: TOKEN_INFORMATION_CLASS) -> io::Result<Self> {
        let mut len = 0u32;
        // SAFETY: a sizing call; it fails with the length we need.
        unsafe { GetTokenInformation(token.0, class, null_mut(), 0, &mut len) };
        // u64 cells keep the header aligned.
        let mut buf = vec![0u64; (len as usize).div_ceil(8).max(1)];
        // SAFETY: the buffer holds `len` bytes.
        check(unsafe {
            GetTokenInformation(token.0, class, buf.as_mut_ptr().cast(), len, &mut len)
        })?;
        Ok(Self(buf))
    }
}

#[cfg(test)]
#[path = "tests/token.rs"]
mod tests;
