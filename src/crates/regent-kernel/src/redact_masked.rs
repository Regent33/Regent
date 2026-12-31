//! Spotting a value `redact_secrets` masked, so it is never written back over
//! the real one (critic round 3: the agent read `DB_PASSWORD=***` from masked
//! output, wrote the file back, and the secret on disk became `***`).

/// Whether `text` carries a masked value: `***` right after a known key
/// prefix (`sk-ant-***`), after an auth scheme (`Bearer ***`), or after a
/// credential field and `=` or `:` (`DB_PASSWORD=***`, `"token": "***"`).
/// A bare `***` (markdown, a rating) is not one.
#[must_use]
pub fn contains_masked_secret(text: &str) -> bool {
    text.match_indices("***")
        .any(|(at, _)| masks_a_secret(&text[..at]))
}

/// Whether what precedes a `***` makes it a masked value.
fn masks_a_secret(before: &str) -> bool {
    use crate::redact_names::{AUTH_SCHEMES, SECRET_PREFIXES, is_credential_key};
    if SECRET_PREFIXES.iter().any(|p| before.ends_with(p)) {
        return true;
    }
    let quotes: &[char] = &['"', '\''];
    let lead = before.trim_end().trim_end_matches(quotes).trim_end();
    let word = |s: &str| {
        s.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .next()
            .unwrap_or("")
            .to_owned()
    };
    if AUTH_SCHEMES
        .iter()
        .any(|s| word(lead).eq_ignore_ascii_case(s))
    {
        return true;
    }
    lead.strip_suffix(['=', ':'])
        .map(|name| word(name.trim_end().trim_end_matches(quotes)))
        .is_some_and(|name| is_credential_key(&name))
}

#[cfg(test)]
mod tests {
    use super::contains_masked_secret;

    #[test]
    fn masked_values_are_recognised_in_every_shape_redaction_produces() {
        for text in [
            "DB_PASSWORD=***",
            "export SLACK_BOT_TOKEN=***\n",
            "smtp_pass: ***",
            r#"{"password": "***"}"#,
            "key = sk-ant-***",
            "Authorization: Bearer ***",
        ] {
            assert!(contains_masked_secret(text), "missed: {text}");
        }
    }

    #[test]
    fn stars_that_are_not_a_masked_value_pass() {
        for text in [
            "***bold italic***",
            "rating: ***",
            "PORT=8080",
            "a footnote***",
            "MAX_TOKENS=1000",
        ] {
            assert!(!contains_masked_secret(text), "false hit: {text}");
        }
    }
}
