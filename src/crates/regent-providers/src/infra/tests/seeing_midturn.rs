//! A picture that comes while a turn runs, and where it stands in the request.

use super::tests::showing;
use crate::infra::adapters::build_payload;
use regent_kernel::{ChatMessage, ToolCall};

/// Taken in the middle of a turn, it stands behind the results of that step, and
/// everything before it is sent as it was: a changed beginning is never cached.
#[test]
fn a_look_in_the_middle_of_a_turn_goes_behind_its_result() {
    let mut request = showing();
    let calls = ["look", "clock"].map(|id| ToolCall {
        id: id.into(),
        name: "computer_use".into(),
        arguments: "{}".into(),
    });
    request.messages.extend([
        ChatMessage::assistant(None, calls.to_vec()),
        ChatMessage::tool_result("look", "computer_use", "attached"),
        ChatMessage::tool_result("clock", "current_time", "noon"),
    ]);
    let mut plain = request.clone();
    plain.picture = None;
    request.picture.as_mut().unwrap().call = "look".into();
    let mut sent = build_payload("m", &request);
    let messages = sent["messages"].as_array_mut().unwrap();
    let last = messages.pop().unwrap();
    assert_eq!(last["role"], "user");
    assert!(
        last["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("never follow")
    );
    assert_eq!(
        last["content"][1]["image_url"]["url"],
        "data:image/jpeg;base64,UElYRUxT"
    );
    assert_eq!(sent, build_payload("m", &plain));
}
