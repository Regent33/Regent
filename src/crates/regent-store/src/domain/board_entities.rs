//! A card on the work board, and what a named agent remembers (ADR-054).

/// A kanban task on the multi-agent work board.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KanbanTaskRow {
    pub id: String,
    pub board: String,
    pub title: String,
    pub description: String,
    /// `todo` | `in_progress` | `in_review` | `done` | `blocked`.
    pub status: String,
    /// Worker profile that claimed it (None while unclaimed).
    pub assignee: Option<String>,
    pub created_at: f64,
    pub updated_at: f64,
    /// The owner wrote it, not a model that may have read a page.
    pub by_owner: bool,
    /// Started by hand: it runs also while agents don't work by themselves.
    pub wanted: bool,
    /// What the owner said when they sent it back.
    pub feedback: Option<String>,
    /// Its latest run in the job ledger. The rest is read from there.
    pub job_id: Option<String>,
    pub running: bool,
    pub activity: Option<String>,
    pub result: Option<String>,
    pub error: Option<String>,
    /// What its words or its result may come from, if not from the owner.
    pub outside: Option<String>,
}

/// Who a note came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteSource {
    /// The owner wrote it.
    Owner,
    /// What the owner said when a task came back.
    SentBack,
    /// The agent learned it in a task.
    Task,
}

impl NoteSource {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::SentBack => "sent_back",
            Self::Task => "task",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewNote {
    pub agent: String,
    pub content: String,
    pub source: NoteSource,
    /// The task it is about, by its title.
    pub about: Option<String>,
    /// What the agent had read by then ("a web page"), if anything.
    pub outside: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AgentNote {
    pub id: i64,
    pub content: String,
    pub source: String,
    pub about: Option<String>,
    pub outside: Option<String>,
    /// Waits for the owner's yes.
    pub asks: bool,
    pub created_at: f64,
}

impl AgentNote {
    /// The note as its agent reads it. The owner's words about one task stay a
    /// quote about that task: told as an order, a wish for once became a habit.
    /// What came from outside says so for good, also after the owner's yes.
    #[must_use]
    pub fn line(&self) -> String {
        let text = &self.content;
        match (self.source.as_str(), &self.about, &self.outside) {
            ("sent_back", Some(task), _) => {
                format!("When \"{task}\" came back, the person said: \"{text}\"")
            }
            (_, _, Some(from)) => format!("{text} (you read this in {from})"),
            _ => text.clone(),
        }
    }
}
