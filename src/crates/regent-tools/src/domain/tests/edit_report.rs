use super::*;

const FILE: &str = "use a;\nuse b;\n\nfn one() {\n    first();\n    second();\n}\n\nfn two() {}\n";

#[test]
fn an_edit_says_where_its_text_stands() {
    let after = FILE.replace(
        "    first();\n",
        "    first();\n    more();\n    even_more();\n",
    );
    let said = stands(FILE, &after);
    assert_eq!(
        said,
        "3: \n4: fn one() {\n5:     first();\n6-7: (your text)\n8:     second();\n9: }\n10: "
    );
    let gone = FILE.replace("    first();\n", "");
    assert!(
        stands(FILE, &gone)
            .contains("4: fn one() {\n(removed here, before line 5)\n5:     second();")
    );
}

#[test]
fn a_snippet_that_drifted_is_answered_with_what_is_there() {
    let old = "fn one() {\n    first();\n    third();\n}";
    let said = why_not(FILE, old, "x", &EditError::NotFound);
    assert!(
        said.contains("4: fn one() {\n5:     first();\n6:     second();\n7: }"),
        "{said}"
    );
    let nowhere = why_not(FILE, "class Other:\n    pass", "x", &EditError::NotFound);
    assert!(nowhere.contains("search for it"), "{nowhere}");
}

#[test]
fn an_edit_made_twice_is_told_so() {
    let new = "fn one() {\n    first();\n    second();\n}";
    let said = why_not(FILE, "fn one() {}", new, &EditError::NotFound);
    assert!(said.contains("there already, at line 4"), "{said}");
}

#[test]
fn a_snippet_found_twice_says_where() {
    let said = why_not("a\nb\na\n", "a", "c", &EditError::Ambiguous { count: 2 });
    assert!(said.contains("2 matches, at lines 1, 3"), "{said}");
}
