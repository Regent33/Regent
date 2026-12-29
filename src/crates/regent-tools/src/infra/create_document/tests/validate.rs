//! Per-format presence, density and layout checks (`validate.rs`).

use super::*;
use serde_json::{from_value, json};

#[test]
fn a_known_pptx_layout_validates() {
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Cover"}, {"title": "Points", "layout": "grid"}]
    }))
    .unwrap();
    assert!(spec.validate().is_ok());
}

#[test]
fn a_bogus_pptx_layout_is_named_in_the_error() {
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Ferrari vs Lamborghini", "layout": "compare"}]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(err.contains("compare"), "layout value must be named: {err}");
    assert!(err.contains("Ferrari"), "slide title must be named: {err}");
}

/// The measured shape of the deck the owner reported: 28 bullets on one
/// slide, which overlapped into an unreadable block.
#[test]
fn an_overcrowded_slide_is_refused_with_instructions() {
    let bullets: Vec<String> = (0..28).map(|i| format!("point {i}")).collect();
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Awards & Recognition", "bullets": bullets}]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(
        err.contains("Awards & Recognition"),
        "names the slide: {err}"
    );
    assert!(err.contains("28 bullets"), "names the count: {err}");
    assert!(err.contains("split"), "says what to do: {err}");
}

/// The measured shape of a real run: 24 slides and 18 sections with no
/// image, table, chart or element anywhere. Every visual field is optional,
/// so omitting all of them is always the least work — which is exactly how
/// every document ends up looking the same.
#[test]
fn a_long_text_only_document_is_refused() {
    let slides: Vec<_> = (0..24)
        .map(|i| json!({"title": format!("Slide {i}"), "bullets": ["a", "b"]}))
        .collect();
    let deck: DocumentSpec = from_value(json!({"format": "pptx", "slides": slides})).unwrap();
    let err = deck.validate().unwrap_err();
    assert!(err.contains("24 slides"), "names the size: {err}");
    assert!(err.contains("query"), "offers the cheapest fix: {err}");

    let sections: Vec<_> = (0..18)
        .map(|i| json!({"heading": format!("S{i}"), "paragraphs": ["text"]}))
        .collect();
    let doc: DocumentSpec = from_value(json!({"format": "pdf", "sections": sections})).unwrap();
    assert!(doc.validate().unwrap_err().contains("18 sections"));
}

/// A deck with no visuals is usually also too dense, and reporting the two
/// separately cost a guaranteed second rejection — the model fixed the
/// visuals, resent, and was refused again for crowding it had never been
/// told about. Two red errors in a row for one deck.
#[test]
fn a_deck_failing_both_rules_is_told_both_at_once() {
    let slides: Vec<_> = (0..20)
        .map(|i| {
            json!({
                "title": format!("Slide {i}"),
                "bullets": (0..14).map(|b| format!("point {b}")).collect::<Vec<_>>(),
            })
        })
        .collect();
    let spec: DocumentSpec = from_value(json!({"format": "pptx", "slides": slides})).unwrap();
    let err = spec.validate().unwrap_err();
    assert!(
        err.contains("nothing visual"),
        "names the visual problem: {err}"
    );
    assert!(err.contains("more than fits"), "and the density one: {err}");
    assert!(err.contains("2 fix(es)"), "counts them: {err}");
}

#[test]
fn one_visual_anywhere_is_enough_and_short_documents_are_exempt() {
    let mut slides: Vec<_> = (0..24)
        .map(|i| json!({"title": format!("Slide {i}"), "bullets": ["a"]}))
        .collect();
    slides[7] = json!({"title": "Cast", "table": {"headers": ["a"], "rows": [["b"]]}});
    let deck: DocumentSpec = from_value(json!({"format": "pptx", "slides": slides})).unwrap();
    assert!(deck.validate().is_ok(), "one table is enough");

    // A four-slide deck is short enough that plain text is a fair choice.
    let short: Vec<_> = (0..4)
        .map(|i| json!({"title": format!("S{i}"), "bullets": ["a"]}))
        .collect();
    let brief: DocumentSpec = from_value(json!({"format": "pptx", "slides": short})).unwrap();
    assert!(brief.validate().is_ok());

    // Authored HTML is the model designing the page itself — more than the
    // rule asks for, so it does not also demand a figure.
    let sections: Vec<_> = (0..18)
        .map(|i| json!({"heading": format!("S{i}")}))
        .collect();
    let authored: DocumentSpec = from_value(json!({
        "format": "pdf", "sections": sections, "html": "<h1>Designed</h1>"
    }))
    .unwrap();
    assert!(authored.validate().is_ok());
}

/// A 13-card grid ran clean off the bottom of the slide. The cards have a
/// minimum height, so this ceiling is geometry, not taste — and it is
/// lower than the plain-bullet one.
#[test]
fn a_grid_is_capped_lower_than_a_bullet_list() {
    let items: Vec<String> = (0..13).map(|i| format!("cast member {i}")).collect();
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Main Cast", "layout": "grid", "bullets": items}]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(err.contains("13 cards"), "names the count: {err}");
    assert!(err.contains("run off the bottom"), "says why: {err}");

    // The same 13 as a plain list is judged by the bullet rule instead.
    let plain: Vec<String> = (0..13).map(|i| format!("cast member {i}")).collect();
    let list: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Main Cast", "bullets": plain}]
    }))
    .unwrap();
    assert!(list.validate().unwrap_err().contains("13 bullets"));

    // Six fits.
    let ok: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Agenda", "layout": "grid",
                    "bullets": ["a", "b", "c", "d", "e", "f"]}]
    }))
    .unwrap();
    assert!(ok.validate().is_ok());
}

#[test]
fn every_crowded_slide_is_reported_at_once() {
    let many: Vec<String> = (0..20).map(|i| format!("p{i}")).collect();
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [
            {"title": "Fine", "bullets": ["a", "b"]},
            {"title": "First", "bullets": many},
            {"title": "Second", "bullets": (0..30).map(|i| format!("q{i}")).collect::<Vec<_>>()},
        ]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(
        err.contains("First") && err.contains("Second"),
        "both named: {err}"
    );
    assert!(!err.contains("Fine"), "the good slide is not blamed: {err}");
}

#[test]
fn a_paragraph_masquerading_as_a_bullet_is_refused() {
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Synopsis", "bullets": ["x".repeat(406)]}]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(err.contains("406-character"), "names the length: {err}");
    assert!(err.contains("notes"), "offers the alternative: {err}");
}

/// The limits must not refuse an ordinary, well-shaped deck.
#[test]
fn a_normal_deck_still_passes() {
    let spec: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [
            {"title": "Cover", "subtitle": "A deck"},
            {"title": "Findings", "bullets": [
                "Revenue grew 24% year over year",
                "Churn fell to 3.1%, the lowest since 2024",
                "Two enterprise accounts renewed early",
            ]},
        ]
    }))
    .unwrap();
    assert!(spec.validate().is_ok());
}

/// `chart` was a valid layout with nowhere to put the data, so asking for
/// one produced a slide with a heading and nothing under it.
#[test]
fn a_chart_reaches_the_deck_and_its_shape_is_checked() {
    let good = json!({
        "format": "pptx",
        "slides": [{"title": "Growth", "layout": "chart", "chart": {
            "kind": "bar",
            "series": [{"name": "Revenue", "labels": ["Q1", "Q2"], "values": [1.0, 2.0]}]
        }}]
    });
    let spec: DocumentSpec = from_value(good).unwrap();
    assert!(spec.validate().is_ok());

    let mismatched: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Growth", "chart": {
            "kind": "bar",
            "series": [{"name": "Revenue", "labels": ["Q1", "Q2"], "values": [1.0]}]
        }}]
    }))
    .unwrap();
    let err = mismatched.validate().unwrap_err();
    assert!(err.contains("2 labels but 1 values"), "{err}");

    let unknown: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "G", "chart": {"kind": "donut", "series": []}}]
    }))
    .unwrap();
    assert!(unknown.validate().unwrap_err().contains("donut"));
}

#[test]
fn a_table_is_accepted_on_a_section_and_a_slide() {
    let table = json!({"headers": ["Year", "Box office"], "rows": [["2018", "$1.35B"]]});
    let doc: DocumentSpec = from_value(json!({
        "format": "docx",
        "sections": [{"heading": "Numbers", "table": table}]
    }))
    .unwrap();
    assert!(doc.validate().is_ok());
    let deck: DocumentSpec = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "Numbers", "table": table}]
    }))
    .unwrap();
    assert!(deck.validate().is_ok());
}

#[test]
fn an_oversized_table_is_refused_with_the_reason() {
    let wide: Vec<String> = (0..12).map(|i| format!("c{i}")).collect();
    let spec: DocumentSpec = from_value(json!({
        "format": "pdf",
        "sections": [{"heading": "Grid", "table": {"headers": wide, "rows": [["a"]]}}]
    }))
    .unwrap();
    let err = spec.validate().unwrap_err();
    assert!(err.contains("12-column"), "names the width: {err}");

    // A slide is tighter than a page, so rows are capped there and not here.
    let rows: Vec<Vec<String>> = (0..20).map(|i| vec![format!("r{i}")]).collect();
    let long = json!({"headers": ["x"], "rows": rows});
    let page: DocumentSpec =
        from_value(json!({"format": "pdf", "sections": [{"table": long}]})).unwrap();
    assert!(page.validate().is_ok(), "20 rows is fine on a page");
    let deck: DocumentSpec =
        from_value(json!({"format": "pptx", "slides": [{"title": "T", "table": long}]})).unwrap();
    assert!(deck.validate().unwrap_err().contains("20-row"));
}

/// `#[serde(deny_unknown_fields)]` on `Slide` stops the exact incident shape
/// (`items`/`points` on a slide) at deserialization, before validation.
#[test]
fn diagram_items_on_a_slide_fail_to_deserialize() {
    let result: Result<DocumentSpec, _> = from_value(json!({
        "format": "pptx",
        "slides": [{"title": "T", "items": [{"name": "A", "points": ["x"]}]}]
    }));
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("items"),
        "unknown slide field must error: {err}"
    );
}
