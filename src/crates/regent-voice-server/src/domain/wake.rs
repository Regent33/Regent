//! "Hey Regent", found in what this computer's own recognizer heard. Pure:
//! text in, a verdict out. Only the words after the phrase ever leave here.

#[derive(Debug, PartialEq, Eq)]
pub enum Wake {
    /// Someone talking about something else.
    No,
    /// Could still become the phrase: listen a little longer.
    Maybe,
    /// The phrase, and what was asked in the same breath ("" when nothing).
    Heard(String),
}

/// What recognizers write for "hey", and for "Regent" right after it.
const HEY: [&str; 6] = ["hey", "hay", "heya", "hei", "hej", "hi"];
const NAME: [&str; 9] = [
    "regent", "regents", "regent's", "regence", "region", "regions", "reagent", "regen", "rejent",
];
/// "Hey" cut short. Also an ordinary word, so "a regent" counts only on its
/// own: "A regent rules in place of a king" is not a call.
const HALF_HEY: [&str; 5] = ["a", "ay", "eh", "he", "uh"];
/// Said before getting to the point.
const LEAD: [&str; 8] = ["oh", "um", "uh", "okay", "ok", "so", "and", "well"];

/// `done`: the speaker has stopped, so nothing more is coming.
#[must_use]
pub fn wake(heard: &str, done: bool) -> Wake {
    let not_yet = if done { Wake::No } else { Wake::Maybe };
    let words = words(heard);
    let lead = words
        .iter()
        .take(2)
        .take_while(|w| LEAD.contains(&w.text.as_str()))
        .count();
    // "Uh regent": the lead may itself be a half "hey".
    let from = |at: usize| verdict(heard, &words[at..], done);
    match from(lead) {
        Wake::No if lead > 0 => from(lead - 1),
        Wake::Maybe => not_yet,
        found => found,
    }
}

fn verdict(heard: &str, words: &[Word], done: bool) -> Wake {
    let Some(first) = words.first() else {
        return Wake::Maybe;
    };
    let hey = HEY.contains(&first.text.as_str());
    if let Some(name) = first.text.strip_prefix("hey")
        && NAME.contains(&name)
    {
        return Wake::Heard(after(heard, first.end));
    }
    if !hey && !HALF_HEY.contains(&first.text.as_str()) {
        return Wake::No;
    }
    let Some(name) = words.get(1) else {
        return Wake::Maybe;
    };
    if NAME.contains(&name.text.as_str()) {
        let alone = words.len() == 2 || heard[name.end..].starts_with([',', '.', '!', '?']);
        return match (hey, name.text == "regent" && alone) {
            (true, _) => Wake::Heard(after(heard, name.end)),
            // Cut off here it may be "a regent is…": wait for the rest.
            (false, true) if words.len() == 2 && !done => Wake::Maybe,
            (false, true) => Wake::Heard(after(heard, name.end)),
            (false, false) => Wake::No,
        };
    }
    // The piece ended inside the name: "Hey r", and "hey reader" for "hey
    // Reg-". A quick "Hey Regent." is sometimes written "Hey Reg".
    let last = words.len() == 2;
    if done && hey && last && name.text == "reg" {
        return Wake::Heard(String::new());
    }
    if last && (name.text == "r" || name.text.starts_with("re")) {
        Wake::Maybe
    } else {
        Wake::No
    }
}

struct Word {
    text: String,
    end: usize,
}

fn words(heard: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut open = false;
    for (at, c) in heard.char_indices() {
        if !(c.is_alphanumeric() || (open && matches!(c, '\'' | '’'))) {
            open = false;
            continue;
        }
        if !open {
            words.push(Word {
                text: String::new(),
                end: at,
            });
            open = true;
        }
        let word = words.last_mut().expect("just opened");
        let c = if c == '’' { '\'' } else { c };
        word.text.extend(c.to_lowercase());
        word.end = at + heard[at..].chars().next().map_or(1, char::len_utf8);
    }
    words
}

/// What was said after the phrase, without the comma that followed it.
fn after(heard: &str, end: usize) -> String {
    heard[end..]
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim_end()
        .to_owned()
}

#[cfg(test)]
#[path = "wake_tests.rs"]
mod tests;
