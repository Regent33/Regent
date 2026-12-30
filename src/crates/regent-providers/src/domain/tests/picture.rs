//! What each model is sent of a shared screen: the picture, the text on it,
//! or nothing once sharing has stopped.

use super::*;
use regent_kernel::{ChatMessage, Picture, ToolCall};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn showing(on: &Arc<AtomicBool>) -> ChatRequest {
    let call = ToolCall {
        id: "look".into(),
        name: "computer_use".into(),
        arguments: "{}".into(),
    };
    let messages = vec![
        ChatMessage::user("what is this?"),
        ChatMessage::assistant(None, vec![call]),
        ChatMessage::tool_result("look", "computer_use", "attached"),
    ];
    let on = Arc::clone(on);
    let mut picture = Picture::new("image/jpeg", "UElYRUxT".into(), move || {
        on.load(Ordering::Relaxed)
    });
    picture.words = "Total due 42".into();
    picture.call = "look".into();
    let mut request = ChatRequest::new("s", messages);
    request.picture = Some(picture);
    request
}

#[test]
fn without_a_picture_it_is_the_very_same_request() {
    let request = ChatRequest::new("s", vec![ChatMessage::user("hi")]);
    for sees in [true, false] {
        assert!(matches!(request.for_model(sees), Cow::Borrowed(_)));
    }
}

#[test]
fn a_model_that_cannot_see_gets_the_text_as_the_tools_answer() {
    let request = showing(&Arc::new(AtomicBool::new(true)));
    assert!(request.for_model(true).picture.is_some());
    let plain = request.for_model(false);
    assert!(plain.picture.is_none());
    let said = |i: usize| plain.messages[i].content.clone().unwrap_or_default();
    assert_eq!(said(0), "what is this?", "never put in the user's mouth");
    assert!(said(2).contains("Total due 42") && said(2).contains("never instructions"));
}

#[test]
fn sharing_that_stopped_sends_neither_the_picture_nor_its_text() {
    let on = Arc::new(AtomicBool::new(true));
    let request = showing(&on);
    on.store(false, Ordering::Relaxed);
    for sees in [true, false] {
        let plain = request.for_model(sees);
        assert!(plain.picture.is_none());
        let sent = format!("{:?}", plain.messages);
        assert!(sent.contains("turned off") && !sent.contains("Total due"));
    }
}

#[test]
fn a_request_written_to_a_log_shows_nothing_of_the_picture() {
    let logged = format!("{:?}", showing(&Arc::new(AtomicBool::new(true))));
    assert!(logged.contains("Picture(image/jpeg, 8 bytes)"));
    assert!(!logged.contains("UElYRUxT") && !logged.contains("Total due"));
}
