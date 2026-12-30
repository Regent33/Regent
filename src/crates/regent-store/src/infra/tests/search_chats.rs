//! What the App's chat search finds, and what it leaves out.

use super::*;
use regent_kernel::{ChatMessage, SessionId};

fn chat(store: &Store, id: &str, source: &str, texts: &[&str]) {
    let id = SessionId::from_string(id.to_owned());
    store.create_session(&id, source, None, None, None).unwrap();
    for text in texts {
        store
            .append_message(&id, &ChatMessage::user(*text), None, None)
            .unwrap();
    }
}

fn found(store: &Store, words: &str) -> Vec<String> {
    let hits = store.search_chats(words, 10).unwrap();
    hits.into_iter().map(|h| h.session_id).collect()
}

#[test]
fn a_chat_is_found_once_by_all_the_words_in_any_order_and_half_typed() {
    let store = Store::open_in_memory().unwrap();
    chat(
        &store,
        "trip",
        "deacon",
        &["Trains to Kyoto", "Kyoto trains again", "hotel"],
    );
    chat(
        &store,
        "bread",
        "butler",
        &["Trains of thought about bread"],
    );
    chat(&store, "own", "review", &["trains to Kyoto, noted"]);

    assert_eq!(found(&store, "kyoto trai"), ["trip"]);
    assert_eq!(found(&store, "trains").len(), 2);
    assert!(
        found(&store, "trains hotel").is_empty(),
        "both words in one message"
    );
    let hit = &store.search_chats("hotel", 10).unwrap()[0];
    assert_eq!(hit.snippet, ">>>hotel<<<");
}

#[test]
fn what_tools_returned_is_left_out_and_nothing_typed_is_syntax() {
    let store = Store::open_in_memory().unwrap();
    chat(&store, "a", "deacon", &["it's 50% off, right?", "plain"]);
    let id = SessionId::from_string("a".to_owned());
    let tool = ChatMessage::tool_result("c1", "terminal", "zebra listing");
    store.append_message(&id, &tool, None, None).unwrap();

    assert!(found(&store, "zebra").is_empty());
    assert_eq!(found(&store, "it's 50%"), ["a"]);
    for odd in ["", "\"", "AND", "NOT (", "* -", "plain) OR (", "content:"] {
        store.search_chats(odd, 10).unwrap();
    }
    assert_eq!(found(&store, "\"plain"), ["a"]);
}

/// Chinese and Japanese write no spaces: only the first word of a phrase was found.
#[test]
fn a_word_in_the_middle_of_a_phrase_without_spaces_is_found() {
    let store = Store::open_in_memory().unwrap();
    chat(&store, "a", "deacon", &["你好，今天的天气怎么样？"]);
    chat(&store, "b", "deacon", &["明日の天気を教えて"]);
    chat(&store, "c", "deacon", &["The weather today"]);
    chat(&store, "own", "review", &["天气"]);
    assert_eq!(found(&store, "天气"), ["a"]);
    assert_eq!(found(&store, "天気 明日"), ["b"]);
    let hit = &store.search_chats("天气", 10).unwrap()[0];
    assert_eq!(hit.snippet, "你好，今天的>>>天气<<<怎么样？");
}
