//! Where to cut an answer so its first words are heard sooner. The local voice
//! needs about 0.4 s for any piece plus a third of its length, so a short
//! opening starts early and each later piece may be three times as long
//! without leaving a gap. Cuts fall only where a speaker would pause.

const DASHES: [char; 3] = ['—', '–', '-'];
/// Words that start a new clause without a comma.
const JOINERS: [&str; 5] = ["because ", "but ", "although ", "while ", "unless "];
const VERBS: [&str; 8] = [
    "is ", "are ", "was ", "were ", "has ", "have ", "will ", "can ",
];
/// Shorter answers are quick enough whole; a shorter ending isn't worth a cut.
const SHORT: usize = 28;
const ENDING: usize = 12;

#[must_use]
pub fn pieces(text: &str) -> Vec<String> {
    let mut cuts = if text.len() < SHORT {
        Vec::new()
    } else {
        pauses(text)
    };
    cuts.retain(|&cut| text.len() - cut >= ENDING);
    if let Some(cut) = subject(text)
        && cuts.first().is_none_or(|&soonest| soonest > cut)
    {
        cuts.insert(0, cut);
    }
    let mut out = Vec::new();
    let (mut from, mut most) = (0, 0);
    while !cuts.is_empty() && text.len() - from > most {
        let at = cuts.iter().rposition(|cut| cut - from <= most).unwrap_or(0);
        let cut = cuts[at];
        cuts.drain(..=at);
        out.push(spoken(&text[from..cut]));
        most = (cut - from) * 3;
        from = cut;
    }
    out.push(spoken(&text[from..]));
    out
}

/// Where an answer still being written can already start: its first pause, once
/// enough follows that no later word can move it. Byte index of what comes after.
#[must_use]
pub fn first_pause(so_far: &str) -> Option<usize> {
    // Marks may reach over the pause, and are only read as a pair.
    if so_far.len() < SHORT || so_far.contains(['*', '_', '`', '[', '<', '#', '|']) {
        return None;
    }
    let cut = pauses(so_far).into_iter().chain(subject(so_far)).min()?;
    let after = &so_far[cut..];
    (after.trim_start().len() >= ENDING && after.split_whitespace().count() > 3).then_some(cut)
}

/// A dash at the end of a piece is a pause, which the voice reads as a comma.
fn spoken(piece: &str) -> String {
    let words = piece.trim().trim_end_matches(DASHES);
    if words.len() == piece.trim().len() {
        return words.to_owned();
    }
    format!("{},", words.trim_end_matches([' ', ',']))
}

/// Where each clause after the first begins. Nothing inside quotes or
/// brackets, and no comma of a list or a date.
fn pauses(text: &str) -> Vec<usize> {
    let (mut out, mut inside, mut quoted) = (Vec::new(), 0_u32, false);
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '“' => inside += 1,
            ')' | ']' | '”' => inside = inside.saturating_sub(1),
            '"' => quoted = !quoted,
            _ => {}
        }
        let (before, after) = (&text[..i], &text[i + c.len_utf8()..]);
        if inside > 0 || quoted || !before.contains(char::is_alphanumeric) {
            continue;
        }
        let spaced = after.starts_with(' ');
        let clause = after.split([',', ';', ':', '—']).next().unwrap_or(after);
        if match c {
            ',' => {
                spaced
                    && clause.split_whitespace().count() > 2
                    && !(before.ends_with(|c: char| c.is_ascii_digit())
                        && clause
                            .trim_start()
                            .starts_with(|c: char| c.is_ascii_digit()))
            }
            ';' | ':' => spaced,
            '—' => true,
            '–' | '-' => spaced && before.ends_with(' '),
            ' ' => {
                before.split_whitespace().count() > 2
                    && JOINERS.iter().any(|word| after.starts_with(word))
            }
            _ => false,
        } {
            out.push(i + c.len_utf8());
        }
    }
    out
}

/// "The front door | is already locked.": a plain subject of two to four words.
fn subject(text: &str) -> Option<usize> {
    if text.len() < SHORT {
        return None;
    }
    let (i, _) = text.match_indices(' ').take(4).skip(1).find(|(i, _)| {
        let after = &text[i + 1..];
        (8..=26).contains(i)
            && VERBS.iter().any(|verb| after.starts_with(verb))
            && after.split_whitespace().nth(1).is_some()
    })?;
    // Single letters, paths, amounts and dates are not plain words.
    let plain =
        |word: &str| word.len() > 1 && word.chars().all(|c| c.is_ascii_alphabetic() || c == '\'');
    text[..i].split(' ').all(plain).then_some(i)
}

#[cfg(test)]
mod tests {
    use super::{first_pause, pieces};

    #[test]
    fn an_answer_starts_with_a_short_piece_and_the_pieces_grow() {
        for (text, cut) in [
            (
                "Paris — it's been France's capital for a very long time, over a thousand years actually.",
                vec![
                    "Paris,",
                    "it's been France's capital for a very long time,",
                    "over a thousand years actually.",
                ],
            ),
            (
                "366 — the extra day is February 29th, which gets added every four years.",
                vec![
                    "366,",
                    "the extra day is February 29th,",
                    "which gets added every four years.",
                ],
            ),
            (
                "Cut caffeine after early afternoon—it lingers longer than you'd think and quietly wrecks deep sleep.",
                vec![
                    "Cut caffeine after early afternoon,",
                    "it lingers longer than you'd think and quietly wrecks deep sleep.",
                ],
            ),
            (
                "After breakfast, please call me back.",
                vec!["After breakfast,", "please call me back."],
            ),
            (
                "I would take the earlier train because the later one is full.",
                vec![
                    "I would take the earlier train",
                    "because the later one is full.",
                ],
            ),
        ] {
            assert_eq!(pieces(text), cut, "{text}");
        }
    }

    #[test]
    fn a_plain_subject_starts_the_answer_when_no_pause_comes_soon() {
        for (text, head) in [
            ("The front door is already locked.", "The front door"),
            ("Tomorrow morning will be sunny.", "Tomorrow morning"),
        ] {
            let cut = pieces(text);
            assert_eq!(cut[0], head);
            assert_eq!(cut.join(" "), text);
        }
    }

    #[test]
    fn an_answer_still_being_written_starts_at_the_same_pause() {
        // `false`: it is over before the pause is certain.
        for (text, early) in [
            ("Paris — it has been the capital for a long time.", true),
            ("Red, green, blue, and the others are all in the box.", true),
            ("It closes at six on Fridays, so you still have time.", true),
            (
                "I take the early train because the later one is full.",
                true,
            ),
            ("The front door is already locked.", false),
            ("Keep your bedroom cool and dark at night.", false),
        ] {
            let found: Vec<_> = (0..=text.len())
                .filter(|at| text.is_char_boundary(*at))
                .filter_map(|at| first_pause(&text[..at]))
                .collect();
            let first = &pieces(text)[0];
            assert!(found.windows(2).all(|w| w[0] == w[1]), "{text}: moved");
            assert_eq!(!found.is_empty(), early, "{text}");
            if let Some(cut) = found.first() {
                assert_eq!(&pieces(&text[..*cut])[0], first);
            }
        }
        assert_eq!(
            first_pause("**Paris, the capital** of France is a city"),
            None
        );
    }

    #[test]
    fn nothing_is_cut_where_a_speaker_would_not_pause() {
        for text in [
            "Read the file.",
            "One, two!",
            "Section A is a title.",
            "The $900 bill is overdue today.",
            "The smaller one is yours.",
            "Meet me on March 3, 2026 at noon.",
            "It is a well-known 5–10 minute walk.",
            "Take (if you can, please do) the bus.",
            "He said \"wait here, and don't move\" twice.",
        ] {
            assert_eq!(pieces(text), [text]);
        }
        // A list is read in one breath, up to the clause after it.
        assert_eq!(
            pieces("Red, green, blue, and the other colors are all in the box."),
            [
                "Red, green, blue,",
                "and the other colors are all in the box."
            ]
        );
    }

    #[test]
    fn no_word_is_lost_or_said_twice() {
        let text = "Well — honestly, I'd wait: the price drops in May, and then again in June, but the June stock is thin, so buy in May.";
        let words = |s: &str| {
            s.split(|c: char| !c.is_alphanumeric() && c != '\'')
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(words(&pieces(text).join(" ")), words(text));
        assert_eq!(pieces(""), [""]);
    }
}
