//! Whether words sound finished, so an answer can be made ready and a pause
//! need not be waited out. Judged on the listener's own punctuation, which it
//! also puts after half a sentence: a last word that calls for more says no.

/// Nobody stops here: "Tell me about the", "What is the weather in".
const GOES_ON: &str = " a an the and or but so if because as than that this these those to of in \
    on at by for from with without about into over under between is are was were am be been do does \
    did can could will would should may might must have has had my your his her its our their \
    which who whose when while where what how why i we they he she you it's i'm i'd i'll um uh er \
    like just please not no very more also then until unless although though or ";

#[must_use]
pub fn all_said(text: &str) -> bool {
    let text = text.trim_end_matches(['"', '”', ')', ' ', '\n']);
    let least = match text.chars().next_back() {
        Some('?') => 2,
        // Also what a listener writes when it hears nothing more.
        Some('.' | '!') if !text.ends_with("..") => 3,
        _ => return false,
    };
    let words = text.split_whitespace().count();
    let last = text.split_whitespace().next_back().unwrap_or_default();
    let last = last.trim_matches(|c: char| !c.is_alphanumeric());
    let last = last.to_lowercase().replace('’', "'");
    // "What is this?" and "How are you?" are whole questions.
    let asks = text.ends_with('?')
        && " this that these those you i he she they we do for about why how who when where what "
            .contains(&format!(" {last} "));
    words >= least && (asks || !GOES_ON.contains(&format!(" {last} ")))
}

/// They only stopped to think: the last word calls for another, whatever mark
/// the listener put after it. Narrower than `GOES_ON`, where "Look at this" and
/// "Turn it on" are as good as whole.
const CALLS_FOR_MORE: &str = " a an the and or but because as than of at by with from without \
    into between to is are was were am be been do does did can could will would should may \
    might must have has had my your his our their its which whose when while where i we they he \
    she i'm i'd i'll um uh er like just also then until unless although though if ";

#[must_use]
pub fn more_to_come(text: &str) -> bool {
    let text = text.trim();
    let last = text.split_whitespace().next_back().unwrap_or_default();
    let last = last.trim_matches(|c: char| !c.is_alphanumeric());
    let last = last.to_lowercase().replace('’', "'");
    !text.ends_with('?')
        && (text.ends_with([',', ':', ';', '…', '-'])
            || text.ends_with("..")
            || CALLS_FOR_MORE.contains(&format!(" {last} ")) && !last.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{all_said, more_to_come};

    #[test]
    fn a_pause_to_think_is_told_from_an_end() {
        for text in [
            "I want you to.",
            "Open Paint and",
            "So, um.",
            "First,",
            "I was thinking...",
            "Send it to my.",
        ] {
            assert!(more_to_come(text), "{text}");
        }
        for text in [
            "",
            "Open Notepad.",
            "Look at this.",
            "Turn it on.",
            "What is it for?",
            "Stop.",
            "draw a house",
        ] {
            assert!(!more_to_come(text), "{text}");
        }
    }

    #[test]
    fn a_whole_question_or_request_is_all_said() {
        for text in [
            "What's the capital of France?",
            "What is this?",
            "How are you?",
            "What is it for?",
            "Tell me a story.",
            "Turn the volume up!",
            "He said \"stop it now.\"",
        ] {
            assert!(all_said(text), "{text}");
        }
    }

    #[test]
    fn half_a_sentence_is_not() {
        for text in [
            "",
            "Hmm.",
            "Why?",
            "Open Notepad.",
            "Tell me about the.",
            "What's the weather in",
            "What is the?",
            "Would you please.",
            "Find the file and.",
            "I was thinking...",
            "Tell me what you",
            "Look at this.",
        ] {
            assert!(!all_said(text), "{text}");
        }
    }
}
