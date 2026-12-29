use super::own_words;

#[test]
fn reminders_and_editor_notes_go_and_the_words_stay() {
    let text = "<system-reminder>\nToday is Monday\n</system-reminder>\nFix the page\
                <ide_selection>line 3</ide_selection>";
    assert_eq!(own_words(text), "Fix the page");
    let question = "why does <Button> break in <skills>?";
    assert_eq!(own_words(question), question);
    for all in [
        "<environment_context>\n<cwd>/a</cwd>\n</environment_context>",
        "<permissions instructions>be nice</permissions instructions>",
        "# AGENTS.md instructions for /a\n\n<INSTRUCTIONS>x</INSTRUCTIONS>",
        "<system-reminder>it was cut off",
        "[Request interrupted by user for tool use]",
    ] {
        assert_eq!(own_words(all), "", "{all}");
    }
}

#[test]
fn a_command_keeps_what_was_typed_after_it() {
    let command = |args: &str| {
        format!(
            "<command-message>review</command-message>\n<command-name>/review</command-name>\n\
             <command-args>{args}</command-args>"
        )
    };
    let typed = own_words(&command("the login page"));
    assert_eq!(typed, "/review the login page");
    assert_eq!(own_words(&command("")), "");
}

#[test]
fn the_question_after_the_editors_notes_is_what_was_asked() {
    let text = "# Context from my IDE setup:\n\n## Open tabs:\n- a.ts\n\n\
                ## My request for Codex:\nRename it\n";
    assert_eq!(own_words(text), "Rename it");
}
