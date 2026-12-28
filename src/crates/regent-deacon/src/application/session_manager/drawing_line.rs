//! What a chat in the App is told about diagrams: the App draws a json block
//! in an answer as a living picture. Only the App says so (`REGENT_DRAWS`): a
//! terminal or Telegram would show the block as text, and a call has its own,
//! longer directive (`voice_line`).

use super::prompt_lines::{voice_flag_enabled, voice_session_active};

pub(super) fn drawing_line(key: Option<&str>) -> String {
    let draws = voice_flag_enabled(std::env::var("REGENT_DRAWS").ok().as_deref());
    // A platform session (`key`) is read elsewhere, whoever started the deacon.
    if draws && key.is_none() && !voice_session_active() {
        told()
    } else {
        String::new()
    }
}

/// The common kinds with their fields; the `diagrams` skill has the others', so
/// a chat does not carry the whole list.
fn told() -> String {
    let (common, others) = regent_kernel::diagrams::in_short();
    format!(
        "\n\nDIAGRAMS IN THIS CHAT. This app draws a fenced ```json block in your answer as a living \
         picture, right where it stands; the person never sees the JSON. Use one when a picture \
         explains better than words: how something works, a comparison, a history, numbers, maths, \
         science, code or a system, and always when they ask to see or draw something. None for small \
         talk, a short fact or work you are asked to do. Write your answer around it as usual, and never \
         save a diagram to a file or use a tool to draw it. A block is \
         {{\"type\":name,\"title\":text,fields}} in strict JSON with every key quoted, small (about ten \
         items) and true to its numbers. A kind the person names is the kind you use. ? may be left \
         out, [..] is a list, n a number, any other word a short text:{common}\n\
         More kinds, by subject. Before you use one of these, call skill_view with name \"diagrams\" \
         for its fields; one made for the subject beats a plain flow:{others}"
    )
}

#[cfg(test)]
#[path = "tests/drawing_line.rs"]
mod tests;
