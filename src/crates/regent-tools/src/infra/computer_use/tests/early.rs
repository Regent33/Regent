use super::*;

/// Every step that comes out while `call` is written letter by letter, with
/// how much of it was there by then.
fn heard(call: &str) -> Vec<(usize, Value)> {
    let mut written = Written::default();
    let mut out = Vec::new();
    for (i, c) in call.char_indices() {
        let steps = written.push(c.encode_utf8(&mut [0; 4]));
        out.extend(steps.into_iter().map(|step| (i, step)));
    }
    out
}

const FORM: &str = r#"{"action":"set","say":"Filled \"it\" in, {all}.","target":"Name","text":"Ana [Cruz]","then":[{"action":"set","target":"City","text":"Cebu"},{"action":"click","target":"Save"}]}"#;

#[test]
fn a_step_comes_out_once_the_next_one_begins() {
    let heard = heard(FORM);
    let steps: Vec<_> = heard.iter().map(|(_, step)| step.clone()).collect();
    assert_eq!(
        steps,
        [
            json!({"action": "set", "target": "Name", "text": "Ana [Cruz]"}),
            json!({"action": "set", "target": "City", "text": "Cebu"}),
        ]
    );
    // The first with most of the call still to be written; the last never.
    let next = r#"[{"action":"set""#;
    assert_eq!(heard[0].0, FORM.find(next).unwrap() + next.len() - 1);
    // In whatever pieces it comes.
    let mut written = Written::default();
    let all: Vec<Value> = [&FORM[..70], &FORM[70..100], &FORM[100..]]
        .iter()
        .flat_map(|piece| written.push(piece))
        .collect();
    assert_eq!(all, steps);
}

/// 26 s of planning went by before the first line was drawn (the owner's call,
/// 2026-12-28).
#[test]
fn a_drawing_begins_with_its_first_line() {
    let call = r#"{"action":"drag","path":"M 1 1 L 9 9","say":"Drawn.","then":[{"action":"drag","path":"M 2 2 L 8 8"},{"action":"click","target":"Fill"},{"action":"click","target":"Red"}]}"#;
    let heard = heard(call);
    let paths: Vec<_> = heard.iter().map(|(_, step)| &step["path"]).collect();
    assert_eq!(
        paths,
        ["M 1 1 L 9 9", "M 2 2 L 8 8", ""]
            .map(|p| if p.is_empty() { json!(null) } else { json!(p) })
            .iter()
            .collect::<Vec<_>>()
    );
    // A line of the list and not a drawing of its own, which is looked at.
    assert_eq!(of_a_list(&heard[0].1)["one"], true);
    assert_eq!(of_a_list(&heard[2].1), heard[2].1);
    // From where to where may stand behind the list.
    let straight = r#"{"action":"drag","x":1,"y":1,"then":[{"action":"key","keys":"a"},{"action":"key","keys":"b"}],"to_x":9,"to_y":9}"#;
    assert_eq!(self::heard(straight), []);
    // The rest is still the drawing.
    let call: Value = serde_json::from_str(call).unwrap();
    let ran: Vec<Value> = heard.iter().map(|(_, step)| step.clone()).collect();
    let rest = rest(&call, &ran).unwrap();
    assert_eq!(
        (&rest["drawn"], &rest["say"]),
        (&json!(true), &json!("Drawn."))
    );
}

#[test]
fn nothing_runs_early_that_could_mean_something_else_in_the_end() {
    for call in [
        // Where to click stands behind the list.
        r#"{"action":"click","then":[{"action":"key","keys":"enter"},{"action":"key","keys":"tab"}],"x":4,"y":5}"#,
        // Which window, too.
        r#"{"action":"close_window","then":[{"action":"key","keys":"enter"}],"window_id":7}"#,
        r#"{"then":[{"action":"key","keys":"a"},{"action":"key","keys":"b"}],"action":"click","x":1,"y":1}"#,
        r#"{"action":"screenshot","then":[{"action":"key","keys":"enter"}]}"#,
        r#"{"action":"click","target":"Save"}"#,
        "not json at all",
    ] {
        assert_eq!(heard(call), [], "{call}");
    }
    // A step that can't be read ends it there; the whole list tells why.
    let broken =
        r#"{"action":"key","keys":"a","then":[{"action":"fly"},{"action":"key","keys":"b"}]}"#;
    assert_eq!(heard(broken).len(), 1);
}

#[test]
fn what_is_left_is_one_call_with_all_that_was_said_of_the_whole() {
    let call: Value = serde_json::from_str(FORM).unwrap();
    let ran: Vec<Value> = heard(FORM).into_iter().map(|(_, step)| step).collect();
    let left = rest(&call, &ran).unwrap();
    assert_eq!(
        left,
        json!({"action": "click", "target": "Save", "say": "Filled \"it\" in, {all}."})
    );
    let left = rest(&call, &ran[..1]).unwrap();
    assert_eq!(left["target"], "City");
    assert_eq!(left["then"], json!([{"action": "click", "target": "Save"}]));
    // Not how this call begins.
    let other = [ran[0].clone(), json!({"action": "key", "keys": "f5"})];
    assert_eq!(rest(&call, &other), None);
}

#[test]
fn a_drawing_begun_early_is_still_looked_at_before_a_word_about_it() {
    let line = |x: u32| json!({"action": "drag", "x": x, "y": 1, "to_x": 9, "to_y": 9});
    let call = json!({"action": "click", "target": "Pencil", "say": "A house.", "then": [line(1), line(2)]});
    let ran = [json!({"action": "click", "target": "Pencil"}), line(1)];
    let left = rest(&call, &ran).unwrap();
    let last = steps(&left).unwrap().unwrap();
    assert!(draws(&last) && last[0].get("say").is_none(), "{last:?}");
}

#[test]
fn the_answer_names_every_step_in_order() {
    let ran = [r#"{"ok":true,"action":"set \"Name\""}"#.to_owned()];
    let last = r#"{"ok":true,"action":"click","done":true,"steps_done":["set \"City\""]}"#;
    let all: Value = serde_json::from_str(&whole(last, &ran)).unwrap();
    assert_eq!(all["steps_done"], json!(["set \"Name\"", "set \"City\""]));
    assert_eq!(
        (&all["done"], &all["action"]),
        (&json!(true), &json!("click"))
    );
}

/// "Added that to Wishes." as a step of its own: the step before it is the last
/// one, and has to be seen to work (2026-12-28).
#[test]
fn a_step_before_words_of_the_whole_waits_for_them() {
    let call = r#"{"action":"key","keys":"end","then":[{"action":"type","text":"Hi"},{"action":"say","say":"Added."}]}"#;
    let ran: Vec<Value> = heard(call).into_iter().map(|(_, step)| step).collect();
    assert_eq!(ran, [json!({"action": "key", "keys": "end"})]);
    let left = rest(&serde_json::from_str(call).unwrap(), &ran).unwrap();
    let left = steps(&left).unwrap().unwrap();
    assert_eq!(
        left,
        [json!({"action": "type", "text": "Hi", "say": "Added."})]
    );
}
