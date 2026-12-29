//! Unit tests for `turn_setup_label` (file-size rule; #[path]).
use super::*;

fn answers(needs: f64, documents: f64, lookup: (&str, f64)) -> Value {
    json!({
        "needs_tools": {"type": "noul", "noul": needs},
        "grp_documents": {"type": "noul", "noul": documents},
        "prefetch": {"type": "choice", "choice": lookup.0, "confidence": lookup.1},
    })
}

#[test]
fn a_turn_that_made_a_deck_matches_a_documents_prediction() {
    let calls = [
        ("read_document", json!({"path": "notes.docx"})),
        ("create_document", json!({"kind": "pptx"})),
    ];
    let l = label(&answers(0.95, 0.96, ("none", 0.9)), &calls);
    assert_eq!(l["truth"]["groups"], json!(["documents"]));
    assert_eq!(l["verdict"], "correct", "{l}");
}

#[test]
fn a_chat_with_no_tools_and_a_quiet_prediction_is_correct() {
    let l = label(&answers(0.05, 0.05, ("none", 0.9)), &[]);
    assert_eq!(l["truth"]["needs_tools"], false);
    assert_eq!(l["verdict"], "correct");
}

#[test]
fn each_miss_is_scored_on_its_own() {
    // Predicted documents; the turn only checked the time.
    let calls = [("current_time", json!({}))];
    let l = label(&answers(0.9, 0.9, ("none", 0.9)), &calls);
    assert_eq!(l["match"]["needs_tools"], true);
    assert_eq!(l["match"]["groups"], false);
    assert_eq!(
        l["match"]["lookup"], false,
        "the turn's own lookup was the time"
    );
    assert_eq!(l["verdict"], "wrong");
}

#[test]
fn screen_lookups_depend_on_the_action() {
    let shot = [(
        "computer_use",
        json!({"action": "screenshot", "question": "q"}),
    )];
    assert_eq!(truth(&shot)["lookup"], "screen");
    let click = [("computer_use", json!({"action": "click", "x": 1, "y": 2}))];
    assert_eq!(truth(&click)["lookup"], "none");
    // A weak lookup guess counts as "none".
    assert_eq!(
        predicted(&answers(0.1, 0.1, ("memory", 0.6)))["lookup"],
        "none"
    );
}

#[test]
fn software_work_is_labelled_from_edits_terminal_and_code_task() {
    for tool in [
        "file_edit",
        "write_file",
        "apply_patch",
        "terminal",
        "code_task",
    ] {
        assert_eq!(truth(&[(tool, json!({}))])["software"], true, "{tool}");
    }
    assert_eq!(truth(&[("weather", json!({}))])["software"], false);
    assert_eq!(truth(&[])["software"], false);
}

#[test]
fn a_superpowers_prediction_is_scored_against_software_work() {
    let mut a = answers(0.9, 0.1, ("none", 0.9));
    a["superpowers"] = json!({"type": "noul", "noul": 0.95});
    let built = label(&a, &[("terminal", json!({"command": "cargo test"}))]);
    assert_eq!(built["match"]["software"], true, "{built}");
    let chat = label(&a, &[("weather", json!({}))]);
    assert_eq!(chat["match"]["software"], false, "{chat}");
    assert_eq!(chat["verdict"], "wrong");
}
