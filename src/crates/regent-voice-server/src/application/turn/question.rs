//! The spoken form of a question card. Split from `turn.rs` (file-size
//! rule).

use super::*;

/// A card's text in the pieces a person would pause between.
fn pieces(text: &str) -> Vec<String> {
    let mut split = SentenceSplitter::new();
    let mut out = split.push(text);
    out.extend(split.flush());
    if let Some((what, action)) = out.first().and_then(|s| s.split_once(": ")) {
        let start = [format!("{what}:"), action.to_owned()];
        out.splice(..1, start);
    }
    out
}

impl Synth {
    /// Reads a card aloud, a piece at a time: it starts sooner, and the other
    /// window's answer can use the one local voice in between. The words are
    /// announced whole first, for the client's echo veto.
    pub(super) async fn card(&mut self, prompt: &str) {
        let Some(tts) = self.engines.tts.clone() else {
            return;
        };
        self.announce(prompt).await;
        for piece in pieces(&strip_markdown(&strip_spoken(prompt))) {
            if self.out.is_closed() {
                return;
            }
            let voice = tts.clone();
            let spoken = tokio::task::spawn_blocking(move || voice.synthesize(piece.trim()))
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
            match spoken {
                Ok(audio) => {
                    self.cached(&B64.encode(regent_speech::wav::encode(&audio)))
                        .await;
                }
                Err(e) => return self.failed(&e).await,
            }
        }
    }
}

/// A longer command than this isn't read out whole: its card shows it.
const READ_OUT: usize = 200;

/// The start of a permission, and where the rest of it is.
fn start_of(prompt: &str) -> String {
    let start: String = prompt.chars().take(READ_OUT * 3 / 4).collect();
    let start = start
        .rsplit_once(' ')
        .map_or(start.as_str(), |(whole, _)| whole);
    format!("{start}, and more. Read the card before you say yes. Allow it?")
}

/// What Regent SAYS when a question card appears: the first question's prompt,
/// then its options read out, so a caller who is not looking at the screen can
/// still answer. Returns `None` for a malformed payload rather than speaking
/// JSON at someone.
pub(super) fn spoken_question(questionnaire: &serde_json::Value) -> Option<String> {
    let question = questionnaire.get("questions")?.as_array()?.first()?;
    let mut said = question.get("prompt")?.as_str()?.trim().to_owned();
    if said.is_empty() {
        return None;
    }
    let id = questionnaire.get("id").and_then(serde_json::Value::as_str);
    let permission = id.is_some_and(|id| id.starts_with("approve-"));
    if permission && said.contains("{\"") {
        // Nobody wants to hear a program, or the number of a job.
        let what = said.split([':', '(']).next().unwrap_or_default().trim();
        said = format!("{what}. Read the card before you say yes. Allow it?");
    } else if permission && said.chars().count() > READ_OUT {
        said = start_of(&said);
    }
    let labels: Vec<&str> = question
        .get("options")
        .and_then(serde_json::Value::as_array)
        .map(|options| {
            options
                .iter()
                .filter_map(|o| o.get("label")?.as_str())
                .collect()
        })
        .unwrap_or_default();
    match labels.split_last() {
        // "A, B, or C" — the way a person offers a choice out loud.
        Some((last, rest)) if !rest.is_empty() => {
            said.push(' ');
            said.push_str(&rest.join(", "));
            said.push_str(", or ");
            said.push_str(last);
            said.push('.');
        }
        Some((only, _)) => {
            said.push(' ');
            said.push_str(only);
            said.push('.');
        }
        None => {}
    }
    Some(said)
}
