use super::*;
use crate::domain::apps::App;
use crate::domain::instant::opening_early;
use serde_json::Value;

#[test]
fn the_first_request_is_finished_once_they_talk_past_it() {
    for (so_far, first) in [
        ("Open Notepad", None),
        ("Open Notepad and", None),
        ("Open Notepad and type", None),
        ("Open Notepad and type hello", Some("Open Notepad")),
        ("Open Notepad, then type hello", Some("Open Notepad,")),
        ("Open Notepad. Type hello.", Some("Open Notepad.")),
        (
            "Hey Regent, open Chrome and go to",
            Some("Hey Regent, open Chrome"),
        ),
        ("What is this and why is it", Some("What is this")),
        ("Tell me a joke about cats", None),
        ("", None),
    ] {
        assert_eq!(first_request(so_far).as_deref(), first, "{so_far:?}");
    }
}

#[test]
fn second_thoughts_stop_it() {
    for said in [
        "Open Notepad, no wait, open Word",
        "Open Notepad and, actually, open Word",
        "Open Notepad and never mind that",
        "Open Notepad, sorry, I meant Word",
        "Open Notepad, if it is installed",
        "Open Notepad when I say so, okay",
        "Open Notepad, but not yet please",
        "Open Notepad, or rather Word please",
        "Don't open Notepad and don't type",
    ] {
        assert_eq!(first_request(said), None, "{said:?}");
    }
}

#[test]
fn it_listens_on_only_while_it_could_still_be_one() {
    for said in [
        "",
        "Open",
        "Hey Regent",
        "please open",
        "Okay, launch Chrome",
        "Can you",
    ] {
        assert!(may_open(said), "{said:?}");
    }
    for said in [
        "What is this",
        "Scroll down and",
        "Tell me",
        "The open file",
    ] {
        assert!(!may_open(said), "{said:?}");
    }
}

/// Made-up sentences in two voices, as this computer's recogniser heard them
/// while they were still being spoken (`regent-voice-server/tests/so_far.rs`).
#[test]
fn half_of_the_requests_start_before_the_sentence_ends_and_no_change_of_mind_does() {
    let apps: Vec<App> = [
        "Notepad",
        "Google Chrome",
        "Calculator",
        "Spotify",
        "Paint",
        "Microsoft Edge",
        "File Explorer",
    ]
    .iter()
    .filter_map(|name| App::listed(name, name))
    .collect();
    let (mut requests, mut early) = (0, 0);
    for line in include_str!("so_far.jsonl").lines() {
        let clip: Value = serde_json::from_str(line).unwrap();
        let mut opened = None;
        for tried in clip["heard"].as_array().unwrap() {
            let words = tried[2].as_str().unwrap();
            if !may_open(words) {
                break;
            }
            if let Some(first) = first_request(words) {
                opened = opening_early(&first, &apps).map(|command| (command, &tried[1]));
                break;
            }
        }
        if clip["kind"] != "steps" {
            assert!(opened.is_none(), "{clip}");
            continue;
        }
        requests += 1;
        let Some((command, at)) = opened else {
            continue;
        };
        let app = command.args["name"].as_str().unwrap();
        let app = app.rsplit(' ').next().unwrap().to_lowercase();
        let said = clip["said"].as_str().unwrap().to_lowercase();
        assert!(said.contains(&app), "{app} for {said:?}");
        early += usize::from(at.as_u64() < clip["ends"].as_u64());
    }
    println!("{early} of {requests} started before the sentence ended");
    assert!(early * 2 >= requests, "{early} of {requests}");
}
