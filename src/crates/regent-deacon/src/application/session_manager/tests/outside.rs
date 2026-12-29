//! What a chat from outside is told and stored as. The tools and the approvals
//! are in `tests/deacon_basics/outside_chats.rs` and `tests/gateway_live`.

use super::*;
use crate::application::session_manager::build::source_of;
use crate::application::session_manager::lifecycle::SessionKind;

#[test]
fn a_chat_is_stored_under_its_app_and_a_child_of_it_is_not() {
    assert_eq!(platform_of("slack:C1#guest"), "slack");
    assert_eq!(source_of(SessionKind::Chat, Some("slack:C1")), "slack");
    assert_eq!(source_of(SessionKind::Chat, None), "deacon");
    assert_eq!(source_of(SessionKind::CodePlan, Some("slack:C1")), "code");
}
