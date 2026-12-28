//! Regent anywhere: where the caller is, appended to what they said, so a
//! spoken "this" has a referent ("explain this" while pointing at a formula
//! in another app).

/// Longer notes are cut: the note is the App's, but still a size limit.
/// 400: the note now also says to act, not only to look (2026-10-20).
const MAX_NOTE_CHARS: usize = 400;

/// `heard`, plus the note in brackets when there is one. The note is one
/// line: control characters (newlines included) become spaces.
#[must_use]
pub fn with_note(heard: &str, note: Option<&str>) -> String {
    let note: String = note
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_NOTE_CHARS)
        .collect();
    match note.trim() {
        "" => heard.to_owned(),
        note => format!("{heard}\n\n[{note}]"),
    }
}

#[cfg(test)]
mod tests {
    use super::with_note;

    #[test]
    fn the_note_follows_what_was_said() {
        assert_eq!(with_note("explain this", None), "explain this");
        assert_eq!(with_note("explain this", Some("  ")), "explain this");
        assert_eq!(
            with_note(
                "explain this",
                Some("Asked from Chrome.\nPointer at 10,20.")
            ),
            "explain this\n\n[Asked from Chrome. Pointer at 10,20.]"
        );
        let long = "x".repeat(500);
        assert_eq!(with_note("hi", Some(&long)).len(), "hi\n\n[]".len() + 400);
    }
}
