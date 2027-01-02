//! The sandbox token's restricting SIDs (sandbox critic r2 I2).

use super::*;
use crate::infra::windows::spec::{fresh_seed, synthetic_sid};
use windows_sys::Win32::Security::{EqualSid, TOKEN_GROUPS, TokenLogonSid, TokenRestrictedSids};

/// The logon SID, shared by every sandbox and granted the owner's window
/// station and desktop, would let a write-restricted process onto them.
#[test]
fn the_logon_sid_is_not_a_restricting_sid() {
    let sid = || Sid::parse(&synthetic_sid(fresh_seed())).unwrap();
    let token = restricted(&sid(), &sid(), &[]).unwrap();
    let logon = Info::of(&own_token().unwrap(), TokenLogonSid).unwrap();
    // SAFETY: TokenLogonSid fills a TOKEN_GROUPS with one group.
    let logon = unsafe { (*logon.0.as_ptr().cast::<TOKEN_GROUPS>()).Groups[0].Sid };
    let restricting = Info::of(&token, TokenRestrictedSids).unwrap();
    // SAFETY: TokenRestrictedSids fills a TOKEN_GROUPS of `GroupCount`.
    let groups = unsafe {
        let g = restricting.0.as_ptr().cast::<TOKEN_GROUPS>();
        std::slice::from_raw_parts((*g).Groups.as_ptr(), (*g).GroupCount as usize)
    };
    // SAFETY: valid SIDs, alive while their buffers are.
    let found = groups
        .iter()
        .any(|g| unsafe { EqualSid(g.Sid, logon) } != 0);
    assert!(!found, "the logon SID restricts the token");
    assert_eq!(groups.len(), 3, "Everyone, the workspace's and its own");
}
