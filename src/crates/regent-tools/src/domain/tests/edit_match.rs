//! Unit tests for `edit_match` (file-size rule; same module tree via #[path]).
use super::*;

fn edit(src: &str, old: &str, new: &str) -> Result<(String, Matched), EditError> {
    replace_unique(src, old, new)
}

#[test]
fn an_exact_unique_anchor_is_replaced() {
    let (out, how) = edit("let x = 1;\nlet y = 2;", "y = 2", "y = 3").unwrap();
    assert_eq!(out, "let x = 1;\nlet y = 3;");
    assert_eq!(how, Matched::Exact);
}

#[test]
fn a_missing_anchor_is_not_found() {
    assert_eq!(edit("abc", "z", "q"), Err(EditError::NotFound));
}

#[test]
fn a_repeated_exact_anchor_is_ambiguous_and_never_loosened() {
    assert_eq!(
        edit("a a a", "a", "b"),
        Err(EditError::Ambiguous { count: 3 })
    );
}

// A Windows checkout is CRLF; the model writes LF. Exact-only matching
// called every multi-line edit "not found".
#[test]
fn an_lf_snippet_edits_a_crlf_file_and_keeps_it_crlf() {
    let src = "fn a() {\r\n    one();\r\n    two();\r\n}\r\n";
    let (out, how) = edit(
        src,
        "    one();\n    two();",
        "    one();\n    three();\n    two();",
    )
    .unwrap();
    assert_eq!(
        out,
        "fn a() {\r\n    one();\r\n    three();\r\n    two();\r\n}\r\n"
    );
    assert_eq!(how, Matched::LineEndings);
}

#[test]
fn new_lines_written_into_a_crlf_file_are_crlf_too() {
    let src = "a\r\nb\r\n";
    let (out, _) = edit(src, "b", "b\nc").unwrap();
    assert_eq!(out, "a\r\nb\r\nc\r\n", "no bare LF mixed into a CRLF file");
}

#[test]
fn trailing_whitespace_drift_still_matches() {
    let src = "if ok {   \n    go();\t\n}\n";
    let (out, how) = edit(src, "if ok {\n    go();\n}", "if ok {\n    run();\n}").unwrap();
    assert_eq!(out, "if ok {\n    run();\n}\n");
    assert_eq!(how, Matched::Loose);
}

#[test]
fn smart_quotes_and_dashes_match_their_ascii_twins() {
    let src = "say(\u{201c}hi\u{201d}) \u{2014} done\nnext\n";
    let (out, how) = edit(src, "say(\"hi\") -- done", "say(\"bye\") -- done").unwrap();
    assert_eq!(out, "say(\"bye\") -- done\nnext\n");
    assert_eq!(how, Matched::Loose);
}

// A block quoted without its common indent is found, and the replacement gets
// that indent back, so nested code is not flattened.
#[test]
fn a_uniformly_dedented_block_is_found_and_reindented() {
    let src = "impl A {\n    fn f() {\n        x();\n    }\n}\n";
    let (out, how) = edit(src, "fn f() {\n    x();\n}", "fn f() {\n    y();\n}").unwrap();
    assert_eq!(out, "impl A {\n    fn f() {\n        y();\n    }\n}\n");
    assert_eq!(how, Matched::Loose);
}

// Indentation that differs line by line (tabs vs spaces, a moved block) is
// not a match: guessing would write wrongly indented code.
#[test]
fn ragged_indentation_drift_is_not_a_match() {
    let src = "def f():\n\tif x:\n\t\ty()\n";
    assert_eq!(
        edit(src, "    if x:\n        y()", "    if x:\n        z()"),
        Err(EditError::NotFound)
    );
}

#[test]
fn a_loose_match_must_be_unique_too() {
    let src = "go();  \nstop();\ngo();\t\nstop();\n";
    assert_eq!(
        edit(src, "go();\nstop();", "x();"),
        Err(EditError::Ambiguous { count: 2 })
    );
}

// A snippet ending in a newline owns that line's terminator, CR and all.
#[test]
fn a_loose_snippet_ending_in_a_newline_replaces_its_terminator() {
    let (out, how) = edit("a  \r\nb\r\n", "a\n", "z\n").unwrap();
    assert_eq!(out, "z\r\nb\r\n");
    assert_eq!(how, Matched::Loose);
}

// Loose matching compares whole lines only: a fragment of a line never
// matches a different line that merely trims to the same text.
#[test]
fn a_fragment_never_loosely_matches_part_of_a_line() {
    assert_eq!(
        edit("let value = 1;\n", "value = 1 ", "value = 2"),
        Err(EditError::NotFound)
    );
}
