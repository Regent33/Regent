use regent_kernel::RegentError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("write contention: still busy after {attempts} attempts")]
    Contention { attempts: u32 },

    #[error("corrupt row: {0}")]
    CorruptRow(String),

    #[error("unknown session: {0}")]
    UnknownSession(String),

    #[error(
        "persona '{key}' would be {attempted} bytes — over its {limit}-byte budget. The persona \
         rides EVERY turn's system prompt, so keep it tight: consolidate to durable \
         identity/preferences and store episodic facts in memory instead. (Bytes, not \
         characters: accented and non-Latin text costs 2-4 bytes each, so it fits fewer \
         characters than English does)"
    )]
    PersonaBudget {
        key: String,
        attempted: usize,
        limit: usize,
    },

    /// The persona rides every prompt, so it gets the memory write gate.
    #[error(
        "persona '{key}' was not saved: it reads like an instruction planted to take Regent \
         over ('{marker}'). Say it in other words if you meant it"
    )]
    PersonaRefused { key: String, marker: &'static str },

    /// What is wrong with a profile's name, or with a picture, in words for the owner.
    #[error("{0}")]
    Profile(String),

    /// What is wrong with an agent's note, in words for the owner.
    #[error("{0}")]
    Board(String),

    /// One live job per folder (workers T6): the id of the job already there.
    #[error("{0} is already working in this folder")]
    FolderBusy(String),
}

impl From<StoreError> for RegentError {
    fn from(value: StoreError) -> Self {
        RegentError::Store(value.to_string())
    }
}
