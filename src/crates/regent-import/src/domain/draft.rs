//! A chat while its file is being read: lines go in, a chat comes out.

use super::clean::{clean, one_line};
use super::steps::paragraph;
use super::tool::Tool;
use super::{claude, codex};
use regent_kernel::Role;

const TITLE: usize = 80;
/// A message longer than this is a log or a file somebody pasted.
const LONGEST_MESSAGE: usize = 200_000;
const CUT: &str = "\n\n(The rest was too long to copy.)";
const OPENS_WITH_ANSWER: &str = "(This chat begins with an answer.)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Who {
    /// The person, as the model was shown it.
    Person,
    /// The person, as they typed it. Codex keeps both; this one wins.
    Typed,
    Assistant,
    /// Something the assistant did.
    Step,
}

struct Said {
    who: Who,
    text: String,
    at: f64,
}

/// What the lines so far say.
pub struct Draft {
    tool: Tool,
    pub cwd: Option<String>,
    pub started_at: Option<f64>,
    /// A helper's own run, not a chat somebody had.
    pub helper: bool,
    /// Lines that made sense.
    pub read: usize,
    /// Letters kept so far.
    pub letters: usize,
    /// The name the person gave it, and the one the tool made up.
    pub(super) named: Option<String>,
    pub(super) guessed: Option<String>,
    said: Vec<Said>,
    /// When the newest line with a time was written.
    pub last_at: f64,
}

/// A chat, ready to be stored.
#[derive(Debug, PartialEq)]
pub struct Chat {
    pub title: String,
    pub cwd: Option<String>,
    pub started_at: f64,
    pub messages: Vec<(Role, String, f64)>,
}

impl Draft {
    /// `written_at` stands in for times the file doesn't give.
    #[must_use]
    pub fn new(tool: Tool, written_at: f64) -> Self {
        Self {
            tool,
            cwd: None,
            started_at: None,
            helper: false,
            read: 0,
            letters: 0,
            named: None,
            guessed: None,
            said: Vec::new(),
            last_at: written_at,
        }
    }

    /// Takes in one line. One that makes no sense, such as the half line at the
    /// end of a chat still being written, changes nothing.
    pub fn line(&mut self, raw: &[u8]) {
        let sense = match self.tool {
            Tool::ClaudeCode => claude::line(self, raw),
            Tool::Codex => codex::line(self, raw),
        };
        self.read += usize::from(sense);
    }

    /// The time of the line being read.
    pub(super) fn at(&mut self, stamp: Option<&str>) {
        let Some(time) = stamp.and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()) else {
            return;
        };
        self.last_at = time.timestamp_millis() as f64 / 1000.0;
        self.started_at.get_or_insert(self.last_at);
    }

    pub(super) fn say(&mut self, who: Who, text: String) {
        let text = text.trim();
        // Something typed while the assistant worked is written down twice.
        let again = |last: &Said| last.who == who && who != Who::Step && last.text == text;
        if text.is_empty() || self.said.last().is_some_and(again) {
            return;
        }
        self.letters += text.len();
        self.said.push(Said {
            who,
            text: text.to_owned(),
            at: self.last_at,
        });
    }

    fn person(&self) -> Who {
        let typed = self.said.iter().any(|s| s.who == Who::Typed);
        if typed { Who::Typed } else { Who::Person }
    }

    /// What it is called, once anything says so.
    #[must_use]
    pub fn title(&self) -> Option<String> {
        let person = self.person();
        let first = self.said.iter().find(|s| s.who == person);
        let first = first.map(|s| s.text.as_str());
        [self.named.as_deref(), self.guessed.as_deref(), first]
            .into_iter()
            .flatten()
            .map(|text| one_line(&clean(text), TITLE))
            .find(|title| !title.is_empty())
    }

    /// Whether the person said anything yet.
    #[must_use]
    pub fn has_words(&self) -> bool {
        self.said
            .iter()
            .any(|s| matches!(s.who, Who::Person | Who::Typed))
    }

    /// The chat: user, assistant, user… as Regent keeps its own. `None` when
    /// the person never said anything.
    #[must_use]
    pub fn finish(mut self) -> Option<Chat> {
        if !self.has_words() {
            return None;
        }
        let title = self.title()?;
        let person = self.person();
        let started_at = self.started_at.unwrap_or(self.last_at);
        let mut messages: Vec<(Role, String, f64)> = Vec::new();
        let mut steps: Vec<String> = Vec::new();
        let said = std::mem::take(&mut self.said);
        let mut said = said.into_iter().peekable();
        while let Some(one) = said.next() {
            let (role, text) = match one.who {
                Who::Assistant => (Role::Assistant, one.text),
                Who::Step => {
                    steps.push(one.text);
                    if said.peek().is_some_and(|next| next.who == Who::Step) {
                        continue;
                    }
                    (Role::Assistant, paragraph(&std::mem::take(&mut steps)))
                }
                who if who == person => (Role::User, one.text),
                _ => continue,
            };
            match messages.last_mut() {
                // Regent keeps strictly to turns; the tools write one down in
                // many pieces.
                Some((last, whole, at)) if *last == role => {
                    if whole.len() < LONGEST_MESSAGE {
                        whole.push_str("\n\n");
                        whole.push_str(&text);
                    }
                    *at = one.at;
                }
                _ => {
                    if messages.is_empty() && role == Role::Assistant {
                        messages.push((Role::User, OPENS_WITH_ANSWER.to_owned(), started_at));
                    }
                    messages.push((role, text, one.at));
                }
            }
        }
        for (_, text, _) in &mut messages {
            shorten(text);
            *text = clean(text);
        }
        Some(Chat {
            title,
            cwd: self.cwd,
            started_at,
            messages,
        })
    }
}

fn shorten(text: &mut String) {
    if text.len() <= LONGEST_MESSAGE {
        return;
    }
    let mut cut = LONGEST_MESSAGE;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    text.truncate(cut);
    text.push_str(CUT);
}

#[cfg(test)]
#[path = "tests/draft.rs"]
mod tests;
