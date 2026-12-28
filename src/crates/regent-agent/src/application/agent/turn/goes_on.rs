//! Whether a step on the screen was only the first of what they asked, though
//! the model had an answer ready with it.

use super::promise_check::promises_action;
use super::spoken_point::say;
use regent_kernel::{ChatMessage, ToolCall};
use regent_tools::infra::computer_use::tidy::tidy;
use serde_json::Value;

/// What joins one wish to the next, in the languages Regent speaks.
const MORE: [&str; 16] = [
    " and ",
    " then ",
    " at ",
    " tapos ",
    " saka ",
    " y ",
    " luego ",
    " und ",
    " dann ",
    " et ",
    " puis ",
    " \u{438} ",
    " \u{43f}\u{43e}\u{442}\u{43e}\u{43c} ",
    "\u{7136}\u{540e}",
    "\u{7136}\u{5f8c}",
    "\u{3066}\u{3001}",
];

/// Whether all a call does is get there: open something, bring it forward,
/// scroll to it. "I scrolled to the order section", and nobody had signed or
/// ordered anything (2026-12-28).
pub(super) fn opens(call: &ToolCall) -> bool {
    let args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
    let steps = args["then"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let is = |step: &Value| {
        ["open", "focus_window", "scroll", "maximize"]
            .iter()
            .any(|a| step["action"] == *a)
    };
    call.name == "open_url" || (call.name == "computer_use" && is(&args) && steps.iter().all(is))
}

/// "I'm sketching the three figures": told of a step on the screen, it is
/// about what comes next. They stood in front of one dot (2026-12-28).
fn still_at_it(said: &str) -> bool {
    let said = said.to_lowercase().replace('\u{2019}', "'");
    let mut after = said.split("i'm ").skip(1);
    after.any(|rest| {
        rest.split_whitespace()
            .next()
            .is_some_and(|w| w.ends_with("ing"))
    })
}

/// Whether what was said with these steps is about the ones still to come.
pub(super) fn about_the_rest(assistant: &ChatMessage, spoken: &str) -> bool {
    let on_screen = assistant
        .tool_calls
        .last()
        .is_some_and(|c| c.name == "computer_use");
    promises_action(spoken) || (on_screen && still_at_it(spoken))
}

/// They named something to do besides: "open Paint and draw a house".
pub(super) fn asked_for_more(words: &str) -> bool {
    let words = format!(" {} ", words.to_lowercase().replace([',', '.'], " , "));
    MORE.iter().any(|joint| words.contains(joint))
}

/// "I'm scrolling to the signature", written as the last words of a step that is
/// not the last: they are said on the way, and the model sees what the step left
/// instead of an answer that ended. It had to ask for that look (2026-12-28).
pub(super) fn on_the_way(assistant: &mut ChatMessage) -> bool {
    let on_screen = |c: &&mut ToolCall| c.name == "computer_use";
    for call in assistant.tool_calls.iter_mut().filter(on_screen) {
        call.arguments = tidy(&call.arguments);
    }
    let Some(call) = (assistant.tool_calls.last()).filter(|c| c.name == "computer_use") else {
        return false;
    };
    let Some(said) = say(call).filter(|said| about_the_rest(assistant, said)) else {
        return false;
    };
    let mut args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
    let then = args.get_mut("then").and_then(Value::as_array_mut);
    if let Some(step) = then.and_then(|then| then.last_mut()?.as_object_mut()) {
        step.remove("say");
    }
    if let Some(own) = args.as_object_mut() {
        own.remove("say");
        own.entry("meanwhile").or_insert(said.into());
    }
    if let Some(call) = assistant.tool_calls.last_mut() {
        call.arguments = args.to_string();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn after(args: Value) -> (bool, Value) {
        let call = ToolCall {
            id: "1".into(),
            name: "computer_use".into(),
            arguments: args.to_string(),
        };
        let mut answer = ChatMessage::assistant(None, vec![call]);
        let on = on_the_way(&mut answer);
        let args = serde_json::from_str(&answer.tool_calls[0].arguments).unwrap();
        (on, args)
    }

    #[test]
    fn words_about_the_next_step_are_not_the_last_ones() {
        let said = "I\u{2019}m scrolling to the signature.";
        assert_eq!(
            after(json!({"action": "scroll", "say": said})),
            (true, json!({"action": "scroll", "meanwhile": said}))
        );
        let last = json!({"action": "click", "then": [{"action": "scroll", "say": said}]});
        assert_eq!(
            after(last),
            (
                true,
                json!({"action": "click", "then": [{"action": "scroll"}], "meanwhile": said})
            )
        );
        for done in [
            json!({"action": "click", "say": "Saved it."}),
            json!({"action": "click"}),
        ] {
            assert_eq!(after(done.clone()), (false, done));
        }
    }
}
