//! What Telegram traffic costs before anyone is let in: nothing. The adapter
//! here has no server to talk to, so a download would show up as an error text.

use super::media::Attachment;
use super::*;
use crate::domain::auth::AuthSnapshot;

const TOKEN: &str = "12345:made-up-bot-token";

fn adapter(home: &Path) -> TelegramAdapter {
    let auth = AuthPolicy::new(AuthSnapshot {
        allowlist: ["telegram:1".to_owned()].into(),
        ..AuthSnapshot::default()
    });
    let mut adapter = TelegramAdapter::new(TOKEN).with_auth(Arc::new(auth), home.into());
    // Refuses every connection, so nothing leaves this computer.
    let nowhere = reqwest::Proxy::all("http://127.0.0.1:9").unwrap();
    adapter.client = reqwest::Client::builder().proxy(nowhere).build().unwrap();
    adapter
}

fn photo(user_id: &str) -> Attachment {
    Attachment {
        chat_id: user_id.to_owned(),
        user_id: user_id.to_owned(),
        file_id: "photo1".to_owned(),
        caption: "PAIR-ABC".to_owned(),
        file_name: None,
    }
}

#[tokio::test]
async fn a_strangers_file_is_left_alone_and_their_words_still_arrive() {
    let home = tempfile::tempdir().unwrap();
    let adapter = adapter(home.path());
    let event = adapter.attachment_event(photo("2")).await;
    assert_eq!(event.text, "PAIR-ABC");
    // Someone Regent knows: it does try, and the bot's token, which is part of
    // every Telegram address, is not in what the model reads about the failure.
    let event = adapter.attachment_event(photo("1")).await;
    assert!(
        event.text.contains("couldn't be downloaded"),
        "{}",
        event.text
    );
    assert!(!event.text.contains(TOKEN), "{}", event.text);
}

#[tokio::test]
async fn a_strangers_voice_note_is_neither_transcribed_nor_answered_aloud() {
    let home = tempfile::tempdir().unwrap();
    let adapter = adapter(home.path());
    let note = |user: &str| (user.to_owned(), user.to_owned(), "note1".to_owned());
    assert_eq!(adapter.voice_event(note("2")).await.text, "");
    assert!(!adapter.is_voice_chat("2"));
    assert!(!adapter.voice_event(note("1")).await.text.is_empty());
    assert!(adapter.is_voice_chat("1"));
}
