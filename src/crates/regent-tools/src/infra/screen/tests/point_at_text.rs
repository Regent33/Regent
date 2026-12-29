//! Pointing at text: the words read off the screen, with or without vision.
use super::*;

/// Words 10 px a letter and 20 px high, one line for each entry.
fn page(lines: &[(i32, i32, &str)]) -> Vec<Word> {
    let mut words = Vec::new();
    for (line, (left, top, text)) in lines.iter().enumerate() {
        let mut x = *left;
        for word in text.split(' ') {
            let width = 10 * word.chars().count() as i32;
            let rect = Rect {
                x,
                y: *top,
                width,
                height: 20,
            };
            words.push(Word {
                text: word.into(),
                rect,
                line,
                front: false,
            });
            x += width + 10;
        }
    }
    words
}

async fn ask(eyes: FakeEyes, args: Value) -> (Value, u32, u32) {
    let (tool, eyes, _dir) = tool(eyes, true);
    let out = tool.execute(args, &ctx()).await.unwrap();
    let captures = *eyes.captures.lock().unwrap();
    let looks = eyes.names.lock().unwrap().len() as u32;
    (serde_json::from_str(&out).unwrap(), captures, looks)
}

#[tokio::test]
async fn text_written_in_one_place_needs_no_model() {
    let eyes = FakeEyes {
        words: page(&[(-900, 200, "Revenue grew twelve"), (-900, 224, "percent.")]),
        ..FakeEyes::default()
    };
    let args = json!({"target": "the sentence about revenue",
        "name": "Revenue grew twelve percent.", "mark": "underline", "say": "Here."});
    let (out, captures, looks) = ask(eyes, args).await;
    let p = &out["point"];
    assert_eq!((captures, looks), (0, 0), "no picture was taken or sent");
    assert_eq!(p["via"], "text");
    assert_eq!(
        p["lines"],
        json!([[-900, 200, 190, 20], [-900, 224, 80, 20]])
    );
    assert_eq!((&p["w"], &p["h"]), (&json!(190), &json!(44)));
    assert!(
        out.to_string().len() < 500,
        "it must fit the call's summary"
    );
}

#[tokio::test]
async fn vision_picks_which_of_two_the_words_mean() {
    let eyes = FakeEyes {
        // (1153, 104) in the shot is (-448, 219) on the screen.
        answer: "[POINT:1153,104:total]".into(),
        words: page(&[(-2000, 210, "Total"), (-470, 210, "Total")]),
        ..FakeEyes::default()
    };
    let args = json!({"target": "the total on the right", "name": "Total", "mark": "underline"});
    let (out, _, looks) = ask(eyes, args).await;
    assert_eq!(looks, 1);
    let p = &out["point"];
    assert_eq!(
        (&p["x"], &p["y"], &p["via"]),
        (&json!(-445), &json!(220), &json!("text"))
    );
    assert!(p.get("lines").is_none(), "one line is its own rectangle");
}

#[tokio::test]
async fn a_sentence_only_vision_could_pick_is_underlined_where_it_is_written() {
    let eyes = FakeEyes {
        answer: "[POINT:1153,110:costs] [BOX:1100,90,1300,130] [TEXT:Costs stayed flat.]".into(),
        words: page(&[(-600, 200, "Up. Costs stayed"), (-600, 224, "flat. Good.")]),
        ..FakeEyes::default()
    };
    let args = json!({"target": "the second sentence", "mark": "underline", "say": "Here."});
    let (out, ..) = ask(eyes, args).await;
    let lines = json!([[-560, 200, 120, 20], [-600, 224, 50, 20]]);
    assert_eq!(out["point"]["lines"], lines);
}

#[tokio::test]
async fn words_inside_a_whole_paragraph_win_over_the_paragraph() {
    let paragraph = Candidate {
        name: "Total due is forty two".into(),
        rect: Rect {
            x: -600,
            y: 200,
            width: 400,
            height: 60,
        },
    };
    let eyes = FakeEyes {
        found: vec![paragraph],
        answer: "[POINT:1153,104:total due]".into(),
        words: page(&[(-500, 210, "Total due is forty")]),
        ..FakeEyes::default()
    };
    let args = json!({"target": "the total due", "name": "Total due", "mark": "underline"});
    let (out, ..) = ask(eyes, args).await;
    assert_eq!(
        (&out["point"]["via"], &out["point"]["w"]),
        (&json!("text"), &json!(90))
    );
}

/// The whole answer must fit the call's 500-character summary, or no pointer
/// flies at all: the longest note on the longest passage.
#[tokio::test]
async fn a_note_goes_with_the_point_and_always_fits() {
    let long = "a passage that runs on and on over a good many lines of text";
    let lines: Vec<_> = (0..12)
        .map(|i| (-2560, 1300 + 24 * i, "one two three four five six seven"))
        .collect();
    let name = lines.iter().map(|l| l.2).collect::<Vec<_>>().join(" ");
    let args = |note: &str| json!({"target": long, "name": name, "mark": "underline", "say": "Here.", "note": note});
    let eyes = || FakeEyes {
        words: page(&lines),
        ..FakeEyes::default()
    };
    let (out, ..) = ask(eyes(), args(&long.repeat(3))).await;
    let note = out["point"]["note"].as_str().unwrap();
    assert_eq!(note.chars().count(), 60, "{note}");
    assert!(out["point"]["lines"].as_array().unwrap().len() > 2);
    assert!(out.to_string().len() < 500, "{out}");
    // No words, no note, and room for more of the passage.
    let (out, ..) = ask(eyes(), args(" ")).await;
    assert!(out["point"].get("note").is_none(), "{out}");
    assert_eq!(out["point"]["lines"].as_array().unwrap().len(), 8);
    assert!(out.to_string().len() < 500, "{out}");
}

/// Both of the owner's "where is it" questions ran out of time on a picture
/// model that never answered, though the computer finds names by itself
/// (2026-12-23).
#[tokio::test(start_paused = true)]
async fn a_silent_picture_model_still_leaves_the_name_the_computer_found() {
    let rect = Rect {
        x: -500,
        y: 200,
        width: 100,
        height: 40,
    };
    let export = Candidate {
        name: "Export".into(),
        rect,
    };
    for (found, wants) in [(vec![export], "\"via\":\"uia\""), (vec![], "took too long")] {
        let eyes = FakeEyes {
            found,
            silent: true,
            ..FakeEyes::default()
        };
        let (tool, _eyes, _dir) = tool(eyes, true);
        let out = point(&tool, &ctx()).await;
        assert!(out.contains(wants), "{out}");
    }
}
