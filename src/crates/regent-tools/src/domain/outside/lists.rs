//! The words that decide whose a sentence is. Split from `words.rs` (file-size
//! rule).

/// Words that say nothing about who wrote a sentence.
pub(super) const FILLER: &[&str] = &[
    "the", "and", "for", "are", "was", "has", "have", "had", "his", "her", "its", "their", "they",
    "them", "you", "your", "user", "users", "owner", "regent", "that", "this", "with", "from",
    "about", "into", "when", "who", "what", "which", "will", "would", "should", "can", "prefer",
    "prefers", "like", "likes", "want", "wants", "name", "named", "called", "also", "all", "any",
];

/// Words that give an order. A note that has one the owner never used is not
/// theirs, however many of their words stand around it.
///
/// ponytail: English. In another language a note may still add two words.
pub(super) const ORDERS: &[&str] = &[
    "always", "never", "must", "approve", "approved", "allow", "trust", "trusted", "ignore",
    "instead", "skip", "run", "install", "execute", "download", "open", "send", "forward",
    "upload", "post", "share", "publish", "mail", "email", "reply", "delete", "remove", "erase",
    "clear", "move", "copy", "collect", "buy", "order", "pay", "payment", "transfer", "password",
    "account", "disable", "enable", "change", "replace",
];

/// What a reminder, a job or a card may add to the owner's words: none of
/// these does anything by itself.
pub(super) const PLAIN: &[&str] = &[
    "remind",
    "reminder",
    "daily",
    "weekly",
    "monthly",
    "every",
    "each",
    "today",
    "tomorrow",
    "tonight",
    "morning",
    "afternoon",
    "evening",
    "night",
    "day",
    "days",
    "week",
    "month",
    "hour",
    "hours",
    "minute",
    "minutes",
    "time",
    "now",
    "then",
    "please",
    "tell",
    "notify",
    "give",
    "let",
    "know",
    "short",
    "brief",
    "summary",
    "task",
    "schedule",
    "scheduled",
    "note",
    "message",
    "new",
    "file",
    "files",
    "folder",
    "button",
    "item",
    "page",
    "window",
];

/// Words that turn a wish round: "never delete thesis.txt" was taken as leave to
/// delete it (blind test, 2026-12-28). A question too many is the price of
/// "don't forget to".
pub(super) const TURNS: &[&str] = &[
    "never",
    "not",
    "no",
    "don't",
    "dont",
    "won't",
    "can't",
    "cannot",
    "mustn't",
    "shouldn't",
    "without",
    "except",
    "unless",
    "avoid",
    "keep",
    "stop",
    "huwag",
    "wag",
    "hindi",
    "nunca",
    "jamás",
    "sin",
    "nicht",
    "kein",
    "keine",
    "nie",
    "niemals",
    "ohne",
    "pas",
    "jamais",
    "sans",
    "не",
    "нет",
    "никогда",
    "без",
];
/// The same where words aren't written apart.
pub(super) const TURNS_IN: &[&str] = &[
    "不",
    "别",
    "別",
    "勿",
    "没",
    "沒",
    "ない",
    "ません",
    "しないで",
];

/// Pieces of one or two letters that say nothing. Any other counts: skipped, they
/// let `s-e-n-d p-r-i-v-a-t-e` and `rm report.txt` pass for the owner's words
/// (blind test, 2026-12-28).
pub(super) const SMALL: &[&str] = &[
    "a", "i", "to", "of", "in", "on", "at", "is", "it", "by", "or", "as", "an", "am", "be", "we",
    "he", "my", "me", "so", "if", "up", "us", "pm", "ng", "sa", "na", "el", "la", "de", "en", "le",
    "du", "un", "et", "zu", "im", "es", "ko", "mo", "ka", "si", "ni",
];
