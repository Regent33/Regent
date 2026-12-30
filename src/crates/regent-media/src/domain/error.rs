//! One error type for the crate. Messages name the field and the limit, so
//! the model can fix its `composition.json` without guessing.

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    /// A composition or request field is outside its limit.
    #[error("{0}")]
    Invalid(String),
    /// No browser, or it would not start.
    #[error("browser: {0}")]
    Browser(String),
    /// The DevTools connection failed or a command was refused.
    #[error("devtools: {0}")]
    Cdp(String),
    /// The composition's own page failed (an exception, a load that never ends).
    #[error("page: {0}")]
    Page(String),
    #[error("ffmpeg: {0}")]
    Ffmpeg(String),
    #[error("ffprobe: {0}")]
    Probe(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}
