//! "Go to YouTube": the everyday websites that open on the words alone. Only
//! the ones listed here, so a name heard wrong never opens a stranger's page;
//! any other address is the model's to open.

/// What people call it, and where it is.
const SITES: &[(&str, &str)] = &[
    ("Amazon", "amazon.com"),
    ("Canva", "canva.com"),
    ("ChatGPT", "chatgpt.com"),
    ("Facebook", "facebook.com"),
    ("Figma", "figma.com"),
    ("GitHub", "github.com"),
    ("Gmail", "mail.google.com"),
    ("Google", "google.com"),
    ("Google Calendar", "calendar.google.com"),
    ("Google Docs", "docs.google.com"),
    ("Google Drive", "drive.google.com"),
    ("Google Maps", "maps.google.com"),
    ("Google Sheets", "sheets.google.com"),
    ("Google Slides", "slides.google.com"),
    ("Google Translate", "translate.google.com"),
    ("Hacker News", "news.ycombinator.com"),
    ("Instagram", "instagram.com"),
    ("LinkedIn", "linkedin.com"),
    ("Netflix", "netflix.com"),
    ("Pinterest", "pinterest.com"),
    ("Reddit", "reddit.com"),
    ("Stack Overflow", "stackoverflow.com"),
    ("TikTok", "tiktok.com"),
    ("Twitch", "twitch.tv"),
    ("Twitter", "x.com"),
    ("Wikipedia", "wikipedia.org"),
    ("YouTube", "youtube.com"),
];
const VERBS: &[&str] = &[
    "open up ",
    "open ",
    "go to ",
    "take me to ",
    "pull up ",
    "bring up ",
    "visit ",
];

/// The website that `said` (lower case, politeness already off) asks for: its
/// name as people know it, and its address.
#[must_use]
pub fn asked_to_visit(said: &str) -> Option<(&'static str, &'static str)> {
    let place = VERBS.iter().find_map(|verb| said.strip_prefix(verb))?;
    let place = place.strip_suffix(" website").unwrap_or(place);
    let address = place.replace(" dot ", ".");
    let address = address.strip_prefix("www.").unwrap_or(&address);
    SITES
        .iter()
        .find(|(name, site)| name.eq_ignore_ascii_case(place) || *site == address)
        .copied()
}

#[cfg(test)]
#[path = "tests/sites.rs"]
mod tests;
